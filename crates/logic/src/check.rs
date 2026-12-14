//! The connection check (0.20.4's `ConnectionCheck`): each service Weather uses, asked for the place showing, one
//! after another so each line fills in as it answers, with how long each took. The words are the engine's.

use std::time::Instant;

use weather::check::{self, Outcome, Service};
use weather::place::Place;
use weather::settings::Settings;

use crate::phone::Phone;

fn timed<T>(f: impl FnOnce() -> T) -> (T, i64) {
    let start = Instant::now();
    let r = f();
    (
        r,
        i64::try_from(start.elapsed().as_millis()).unwrap_or(i64::MAX),
    )
}

/// One service's outcome.
pub fn one(phone: &dyn Phone, service: Service, place: Option<&Place>, s: &Settings) -> Outcome {
    let (problem, ms) = match service {
        Service::Radar => timed(|| {
            let radar = place.and_then(|p| weather::radar::for_place(p.lat, p.lon, None));
            let Some(r) = radar else {
                return check::radar_problem(None, 0);
            };
            let pattern = weather::radar::listing_pattern(&r.product(3));
            let listed = phone.ftp().and_then(|mut f| {
                f.cwd(weather::ftp::RADAR_DIR)?;
                f.list(&pattern)
            });
            match listed {
                Ok(names) => check::radar_problem(Some(&r.name), names.len()),
                Err(e) => Some(e),
            }
        }),
        Service::Location => {
            timed(|| check::location_problem(phone.location_allowed(), phone.location_on()))
        }
        _ => match service.url(place, s) {
            Some(url) => timed(|| match phone.fetch(&url) {
                Ok(answer) if service == Service::BomLookup => check::lookup_problem(&answer),
                Ok(_) => None,
                Err(e) => Some(e),
            }),
            None => (None, 0),
        },
    };
    Outcome {
        service,
        ms,
        problem,
    }
}

/// Every service in order; `each` hears each outcome as it comes.
pub fn run(
    phone: &dyn Phone,
    place: Option<&Place>,
    s: &Settings,
    each: &dyn Fn(&Outcome),
) -> Vec<Outcome> {
    Service::ALL
        .iter()
        .map(|svc| {
            let o = one(phone, *svc, place, s);
            each(&o);
            o
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::{vector, Fake};

    #[test]
    fn seven_lines_and_a_summary() {
        let f = Fake::new();
        f.answer("https://api.open-meteo.com/", "{}");
        f.answer(
            "https://api.weather.bom.gov.au/v1/locations?search=",
            &vector("bom-search-bohle-plains.json"),
        );
        let p = Place::new("b", "Bohle Plains", "QLD", -19.31, 146.73);
        let seen = std::cell::Cell::new(0);
        let out = run(&f, Some(&p), &Settings::new(), &|_| {
            seen.set(seen.get() + 1)
        });
        assert_eq!(out.len(), 7);
        assert_eq!(seen.get(), 7);
        assert!(out[0].problem.is_none(), "the internet");
        assert!(out[1].problem.is_some(), "BOM forecasts weren't answered");
        assert!(out[2].problem.is_none(), "BOM knows the place");
        assert_eq!(
            out[5].problem.as_deref(),
            Some(
                weather::check::radar_problem(Some("x"), 0)
                    .unwrap()
                    .replace(
                        "x",
                        &weather::radar::for_place(-19.31, 146.73, None)
                            .unwrap()
                            .name
                    )
                    .as_str()
            )
        );
        assert_eq!(
            check::summary(&out),
            weather::words::w("w_check_some_failed")
        );
    }
}
