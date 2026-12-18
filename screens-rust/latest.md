# screens-rust: cancelled

- commit: 8c0a72d4f9abf221ad9118c6068b4b7585618639
- ref: rust
- run: https://github.com/plentysoftware/plenty-weather/actions/runs/50245606995
- time: 2026-12-18T07:19:46Z

## Errors
```
```
## End of the log
```
warning: plenty-weather@0.22.0: The property 'viewport-y' has been deprecated: Please use 'content-y' instead
warning: plenty-weather@0.22.0:     --> /home/runner/work/plenty-weather/plenty-weather/crates/app/ui/weather.slint:602:51
warning: plenty-weather@0.22.0:      |
warning: plenty-weather@0.22.0:  602 |                     changed shown-tab => { scroll.viewport-y = 0px; }
warning: plenty-weather@0.22.0:      |                                                   ^^^^^^^^^^
    Finished `release` profile [optimized] target(s) in 2m 24s
     Copying libraries to /home/runner/work/plenty-weather/plenty-weather/crates/app/jniLibs
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build 
> Task :app:preBuild UP-TO-DATE
> Task :app:preDebugBuild UP-TO-DATE
> Task :app:mergeDebugNativeDebugMetadata NO-SOURCE
> Task :app:generateDebugResources
> Task :app:packageDebugResources
> Task :shell:preBuild UP-TO-DATE
> Task :shell:preDebugBuild UP-TO-DATE
> Task :shell:processDebugNavigationResources
> Task :app:processDebugNavigationResources
> Task :shell:generateDebugResources
> Task :shell:packageDebugResources
> Task :app:javaPreCompileDebug
> Task :shell:javaPreCompileDebug
> Task :app:generateDebugAssets UP-TO-DATE
> Task :shell:generateDebugAssets UP-TO-DATE
> Task :shell:parseDebugLocalResources
> Task :app:parseDebugLocalResources
> Task :shell:mergeDebugAssets
> Task :shell:generateDebugRFile
> Task :app:generateDebugRFile
> Task :app:mergeDebugAssets
> Task :shell:compileDebugKotlin NO-SOURCE

> Task :shell:compileDebugJavaWithJavac
Note: Some input files use or override a deprecated API.
Note: Recompile with -Xlint:deprecation for details.

> Task :app:compressDebugAssets
> Task :shell:bundleLibCompileToJarDebug
> Task :app:generateDebugGlobalSynthetics
> Task :app:compileDebugKotlin NO-SOURCE
> Task :app:compileDebugJavaWithJavac
> Task :app:compressDebugJavaRes NO-SOURCE
> Task :shell:compressDebugJavaRes NO-SOURCE
> Task :app:mergeDebugJavaResource
> Task :app:desugarDebugFileDependencies
> Task :app:checkDebugDuplicateClasses
> Task :shell:writeDebugAarMetadata
> Task :shell:bundleLibRuntimeToDirDebug
> Task :app:mapDebugSourceSetPaths
> Task :app:checkDebugAarMetadata
> Task :app:compileDebugNavigationResources
> Task :app:createDebugCompatibleScreenManifests
> Task :app:extractDeepLinksDebug
> Task :shell:extractDeepLinksDebug
> Task :app:mergeDebugResources

> Task :shell:processDebugManifest
/home/runner/work/plenty-weather/plenty-weather/plenty-core/crates/plenty-shell/android/src/main/AndroidManifest.xml:95:9-96:96 Warning:
	activity#com.journeyapps.barcodescanner.CaptureActivity@android:screenOrientation was tagged at AndroidManifest.xml:95 to replace other declarations but no other declaration present

> Task :shell:mapDebugSourceSetPaths

> Task :app:processDebugMainManifest
/home/runner/work/plenty-weather/plenty-weather/android/app/src/main/AndroidManifest.xml:20:37-70 Warning:
	android:extractNativeLibs should not be specified in this source AndroidManifest.xml file. See https://d.android.com/guide/topics/manifest/application-element#extractNativeLibs for more information.
The AGP Upgrade Assistant can remove the attribute from the AndroidManifest.xml file and update the build file accordingly. See https://d.android.com/studio/build/agp-upgrade-assistant for more information.

> Task :app:processDebugManifest
> Task :app:processDebugManifestForPackage
> Task :shell:compileDebugLibraryResources
> Task :app:mergeLibDexDebug
> Task :app:mergeDebugJniLibFolders
> Task :shell:mergeDebugJniLibFolders
> Task :shell:mergeDebugNativeLibs NO-SOURCE
> Task :shell:copyDebugJniLibsProjectOnly
> Task :app:processDebugResources
> Task :app:validateSigningDebug
> Task :app:mergeExtDexDebug
> Task :app:dexBuilderDebug
> Task :app:mergeProjectDexDebug
> Task :app:writeDebugAppMetadata
> Task :app:writeDebugSigningConfigVersions
> Task :shell:stripDebugDebugSymbols NO-SOURCE
> Task :shell:checkDebugAarMetadata
> Task :app:mergeDebugNativeLibs
> Task :shell:copyDebugJniLibsProjectAndLocalJars

> Task :app:stripDebugDebugSymbols
Unable to strip the following libraries, packaging them as they are: libplenty_weather.so. Run with --info option to learn more.

> Task :shell:extractDebugAnnotations
> Task :shell:extractDeepLinksForAarDebug
> Task :shell:mergeDebugGeneratedProguardFiles
> Task :shell:mergeDebugConsumerProguardFiles
> Task :shell:prepareDebugArtProfile
> Task :shell:prepareLintJarForPublish
> Task :shell:mergeDebugJavaResource
> Task :shell:syncDebugLibJars
> Task :shell:bundleDebugAar
> Task :shell:assembleDebug

> Task :app:packageDebug
There are no .so files available to package in the APK for arm64-v8a.
There are no .so files available to package in the APK for armeabi-v7a.

> Task :app:createDebugApkListingFileRedirect
> Task :app:assembleDebug
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_4-1797578114214.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-weather/plenty-weather/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 1m 9s
63 actionable tasks: 63 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
```
