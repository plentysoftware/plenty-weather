# household-release: success

- commit: 649fd9400dfe98f681d3fb7aa7c55f2db1d49adc
- ref: main
- run: https://github.com/plentysoftware/plenty-weather/actions/runs/52186697143
- time: 2026-12-27T23:44:03Z

## Errors
```
```
## End of the log
```

> Task :shell:compileReleaseLibraryResources

> Task :app:processReleaseMainManifest
/home/runner/work/plenty-weather/plenty-weather/.household/plenty-connect/app/android/app/src/main/AndroidManifest.xml:7:86-119 Warning:
	android:extractNativeLibs should not be specified in this source AndroidManifest.xml file. See https://d.android.com/guide/topics/manifest/application-element#extractNativeLibs for more information.
The AGP Upgrade Assistant can remove the attribute from the AndroidManifest.xml file and update the build file accordingly. See https://d.android.com/studio/build/agp-upgrade-assistant for more information.

> Task :app:processReleaseManifest
> Task :app:processReleaseManifestForPackage
> Task :shell:bundleLibRuntimeToJarRelease
> Task :app:extractProguardFiles
> Task :app:compressReleaseJavaRes NO-SOURCE
> Task :shell:compressReleaseJavaRes NO-SOURCE
> Task :app:mergeReleaseJavaResource
> Task :app:mergeReleaseStartupProfile
> Task :app:generateReleaseAssets UP-TO-DATE
> Task :shell:generateReleaseAssets UP-TO-DATE
> Task :shell:mergeReleaseAssets
> Task :app:mergeReleaseAssets
> Task :app:compressReleaseAssets
> Task :app:extractReleaseVersionControlInfo
> Task :shell:createFullJarRelease
> Task :shell:extractProguardFiles
> Task :app:processReleaseResources
> Task :shell:generateReleaseLintModel
> Task :app:mergeReleaseGeneratedProguardFiles
> Task :shell:prepareLintJarForPublish
> Task :app:expandReleaseArtProfileWildcards
> Task :app:generateReleaseLintVitalReportModel
> Task :shell:checkReleaseAarMetadata
> Task :shell:extractDeepLinksForAarRelease
> Task :shell:extractReleaseAnnotations
> Task :shell:mergeReleaseConsumerProguardFiles
> Task :shell:mergeReleaseJavaResource
> Task :shell:syncReleaseLibJars
> Task :shell:bundleReleaseLocalLintAar
> Task :shell:lintVitalAnalyzeRelease
> Task :shell:writeReleaseLintModelMetadata
> Task :app:lintVitalAnalyzeRelease
> Task :shell:generateReleaseLintVitalModel
> Task :app:lintVitalReportRelease
> Task :app:lintVitalRelease
> Task :app:collectReleaseDependencies
> Task :app:sdkReleaseDependencyData
> Task :app:writeReleaseAppMetadata
> Task :app:writeReleaseSigningConfigVersions
> Task :shell:stripReleaseDebugSymbols NO-SOURCE
> Task :shell:copyReleaseJniLibsProjectAndLocalJars
> Task :shell:bundleReleaseAar
> Task :shell:mergeReleaseResources
> Task :shell:verifyReleaseResources
> Task :shell:assembleRelease
> Task :app:minifyReleaseWithR8
> Task :app:convertShrunkResourcesToBinaryRelease
> Task :app:compileReleaseArtProfile
> Task :app:optimizeReleaseResources

> Task :app:packageRelease
There are no .so files available to package in the APK for armeabi-v7a.
There are no .so files available to package in the APK for arm64-v8a.

> Task :app:createReleaseApkListingFileRedirect
> Task :app:assembleRelease
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_4-1798414179980.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-weather/plenty-weather/.household/plenty-connect/app/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 1m 25s
83 actionable tasks: 83 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
- screenshots allowed in org.plentysoftware.weather before its first start (su)
Screen: normal, 1080x2400, text 1x (set up by the workflow)

## Plenty Connect app first

- screenshots allowed in org.plentysoftware.connect before its first start (su)

## light

- Settings > Plenty Connect: opened a new screen
- Settings > Plenty Connect > Join Plenty Connect: opened a new screen
- Settings > Plenty Connect > Join Plenty Connect > Scan the QR code: opened a dialog
- Settings > Plenty Connect > Join Plenty Connect > Paste: changed something on the page
- Settings > Plenty Connect > Join Plenty Connect > Join: changed something on the page
- Settings > Other ways to sync: opened a new screen
- Settings > Other ways to sync > Sync with another device, Off: opened a new screen
- Settings > Other ways to sync > Sync with another device, Off > Pair a device: opened a new screen
- Settings > Other ways to sync > Sync through a folder, Off: opened a new screen
- Settings > Other ways to sync > Sync through a folder, Off > Choose folder, None: opened another app (com.google.android.documentsui)
- Settings > Other ways to sync > Sync through a folder, Off > Lock the sync files, Not locked: changed something on the page
- Settings > Your data: opened a new screen
- Settings > Your data > Choose what to export: changed something on the page
- Settings > Your data > Choose what to import: changed something on the page
- Settings > Your data > Transfer between devices: changed something on the page
- Settings > Your data > What's stored: changed something on the page
- Settings > Backups: opened a new screen
- Settings > Backups > Backup folder, Not chosen: opened another app (com.google.android.documentsui)
- Settings > Backups > How often, Off: changed something on the page
- Settings > Backups > Keep, The newest 7: changed something on the page
- Settings > Backups > Password for backups: changed something on the page
- Settings > Backups > Back up now, Never: **nothing happened**
- Settings > Backups > Restore from a backup: opened another app (com.google.android.documentsui)
- Settings > Recycle bin: opened a new screen
- Settings > Recycle bin > Use the recycle bin: changed something on the page
- Settings > Places: opened a new screen
- Settings > Places > Use my location: changed something on the page
- Settings > Places > Mendocino County. Switch place: opened a new screen
- Settings > Places > Mendocino County. Switch place > Mendocino County, My location · follows the phone, 51°, showing: opened a new screen

## Scenarios (checked on the server)

- first install, after the Plenty Connect app: {"devices": [["s1:S6COe5e5tBzXuJimE2A8w6tylnI8b7Q14WrWJtV-a3ZSgUKPdg", "dev_DznjF9FQ.", "removed", null], ["s1:jIYEo06Df8AvMKjxerm92a8Ofv-n3MT2ruZ72uHK7gK3j9zPsWg", "dev_7J5Oms7g.", "on", null]], "records": {"weather": {"per_8v0r--gx.": 2}}}
3 problems
```
