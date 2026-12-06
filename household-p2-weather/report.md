# Household check: org.plentysoftware.weather.debug

## Problems

- Nothing happened after tapping **Settings > Plenty Connect > Connect this app**
- Fresh install after Plenty Connect was joined: the app didn't join through Use Plenty Connect?
Screen: normal, 1080x2400


## Plenty Connect app first


![Plenty Connect app: joined](shots/001-plenty-connect-app-joined.png)  
Plenty Connect app: joined

- the Plenty Connect app joined the test household


## light


![light: first open 1](shots/002-light-first-open-1.png)  
light: first open 1

![light: first open 2](shots/003-light-first-open-2.png)  
light: first open 2

![light: first open 3](shots/004-light-first-open-3.png)  
light: first open 3

![light: after Use Plenty Connect](shots/005-light-after-use-plenty-connect.png)  
light: after Use Plenty Connect

![light: first open 4](shots/006-light-first-open-4.png)  
light: first open 4

![light: after Use Plenty Connect](shots/007-light-after-use-plenty-connect.png)  
light: after Use Plenty Connect

![light: first open 5](shots/008-light-first-open-5.png)  
light: first open 5

![light: after Use Plenty Connect](shots/009-light-after-use-plenty-connect.png)  
light: after Use Plenty Connect

![light: first open 6](shots/010-light-first-open-6.png)  
light: first open 6

![light: after Use Plenty Connect](shots/011-light-after-use-plenty-connect.png)  
light: after Use Plenty Connect

![light: first open 7](shots/012-light-first-open-7.png)  
light: first open 7

![light: after Use Plenty Connect](shots/013-light-after-use-plenty-connect.png)  
light: after Use Plenty Connect

![light: first open 8](shots/014-light-first-open-8.png)  
light: first open 8

![light: after Use Plenty Connect](shots/015-light-after-use-plenty-connect.png)  
light: after Use Plenty Connect

![light: main screen](shots/016-light-main-screen.png)  
light: main screen

![light: tab Today, tab 1 of 5](shots/017-light-tab-today-tab-1-of-5.png)  
light: tab Today, tab 1 of 5

![light: tab Hourly, tab 2 of 5](shots/018-light-tab-hourly-tab-2-of-5.png)  
light: tab Hourly, tab 2 of 5

![light: tab Week, tab 3 of 5](shots/019-light-tab-week-tab-3-of-5.png)  
light: tab Week, tab 3 of 5

![light: tab Radar, tab 4 of 5](shots/020-light-tab-radar-tab-4-of-5.png)  
light: tab Radar, tab 4 of 5

![light: tab Alerts, tab 5 of 5](shots/021-light-tab-alerts-tab-5-of-5.png)  
light: tab Alerts, tab 5 of 5

![light: top bar Weather](shots/022-light-top-bar-weather.png)  
light: top bar Weather

![light: top bar Use my location](shots/023-light-top-bar-use-my-location.png)  
light: top bar Use my location

![light: settings](shots/024-light-settings.png)  
light: settings

![Settings > Plenty Connect](shots/025-settings-plenty-connect.png)  
Settings > Plenty Connect

- Settings > Plenty Connect: opened a new screen or dialog

- Settings > Plenty Connect > Your places: changed something on the page

![Settings > Plenty Connect > Your places (changed)](shots/026-settings-plenty-connect-your-places-changed.png)  
Settings > Plenty Connect > Your places (changed)

- Settings > Plenty Connect > Settings and colours: changed something on the page

![Settings > Plenty Connect > Settings and colours (changed)](shots/027-settings-plenty-connect-settings-and-colours-changed.png)  
Settings > Plenty Connect > Settings and colours (changed)

- Settings > Plenty Connect > Connect this app: **nothing happened**

![Settings > Plenty Connect > Scan the QR code](shots/028-settings-plenty-connect-scan-the-qr-code.png)  
Settings > Plenty Connect > Scan the QR code

- Settings > Plenty Connect > Scan the QR code: opened a new screen or dialog

![Settings > Plenty Connect > Scan the QR code > OK](shots/029-settings-plenty-connect-scan-the-qr-code-ok.png)  
Settings > Plenty Connect > Scan the QR code > OK

- Settings > Plenty Connect > Scan the QR code > OK: opened a new screen or dialog


## Scenarios (checked on the server)


- first install, after the Plenty Connect app: {"devices": [["s1:89Ha94DfkW1_7F_se5ON2FU9Xe2yJo7Y1sS9AIT-RSXkowA3RQ", "dev_2tyNeM0Q.", "removed", null], ["s1:Zi2ldpX96c7jlT6SmAhdekL6azZIVrLrNA9w1W6E_plmVw67tys", "dev_wVTx9KZU.", "on", null]], "records": {"weather": {"per_9ym0z41a.": 2}}}
# The test household

- Declan (admin): the app on the emulator joins as him.
- Sam: shares a calendar (Sam's footy), a note (Holiday ideas) and a list (Camping gear) with Declan, can edit;
  keeps a diary note and a text to himself (Declan must not see them).
- The household: Family calendar (with Dinner at Nan's), School terms (a calendar link, from the server),
  Groceries shopping list, a Wi-Fi note (view only), Aunty May (a family contact), a library card in Wallet.
- Declan's old phone (removed from the server): one of each thing for every app, "From your old phone (…)". They must come back.
- Declan's work phone (still on the server): one of each, "From your other phone (…)". They stay that phone's.
- Recordings (with their audio): from the old phone, a plain one, a WAV meeting with a description, transcript and markers, a FLAC
  song idea and a 41 MB WAV lecture (sent in pieces); one from the work phone; and "Sam's voice memo" shared with Declan, view only.
- Recipes: a meal on the plan with each recipe. Warranty: a warranty. Plants: a home with a plant in it. Files: Declan's settings with two clouds, from the old phone.
- Talk: a contact, a call and a text from each phone (and the same for Contacts, Phone and Messages on their own).

## Server log
```
plenty-connect: not set up yet. Open the web page and use this setup code: TEST-HOUS-EHLD
Plenty Connect 0.20.0 on port 8787, data in /tmp/household-LU2KeN
```
