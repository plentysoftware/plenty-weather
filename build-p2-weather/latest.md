# build-p2-weather: failure

- commit: 3bd8f2eb111b45a088be95d0d917bba570e9abfd
- ref: p2-weather
- run: https://github.com/plentysoftware/plenty-weather/actions/runs/47628243861
- time: 2026-12-06T08:36:59Z

## Errors
```
e: file:///home/runner/work/plenty-weather/plenty-weather/app/src/test/kotlin/org/plentysoftware/weather/RoundTest.kt:23:117 No value passed for parameter 'short'.
e: file:///home/runner/work/plenty-weather/plenty-weather/app/src/test/kotlin/org/plentysoftware/weather/RoundTest.kt:23:117 No value passed for parameter 'text'.
e: file:///home/runner/work/plenty-weather/plenty-weather/app/src/test/kotlin/org/plentysoftware/weather/RoundTest.kt:23:117 No value passed for parameter 'source'.

> Task :app:expandFossReleaseArtProfileWildcards
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/build-1796546020206.json

--
FAILURE: Build failed with an exception.

* What went wrong:
Execution failed for task ':app:compileFossDebugUnitTestKotlin' (registered by plugin 'com.android.internal.application').
> A failure occurred while executing org.jetbrains.kotlin.compilerRunner.btapi.BuildToolsApiCompilationWork
   > Kotlin compiler: NO_VALUE_FOR_PARAMETER
       Kotlin compiler error
         No value passed for parameter 'short'.
```
## End of the log
```
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:142:28 'static field PROTOCOL_YAHOO: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:143:25 'class Im : Any, ContactsContract.CommonDataKinds.CommonColumns, ContactsContract.DataColumnsWithJoins' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:143:28 'static field PROTOCOL_MSN: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:144:25 'class Im : Any, ContactsContract.CommonDataKinds.CommonColumns, ContactsContract.DataColumnsWithJoins' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:144:28 'static field PROTOCOL_ICQ: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:145:25 'class Im : Any, ContactsContract.CommonDataKinds.CommonColumns, ContactsContract.DataColumnsWithJoins' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:145:28 'static field PROTOCOL_SKYPE: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:146:25 'class Im : Any, ContactsContract.CommonDataKinds.CommonColumns, ContactsContract.DataColumnsWithJoins' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:146:28 'static field PROTOCOL_GOOGLE_TALK: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:147:25 'class Im : Any, ContactsContract.CommonDataKinds.CommonColumns, ContactsContract.DataColumnsWithJoins' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:147:28 'static field PROTOCOL_QQ: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:148:25 'class Im : Any, ContactsContract.CommonDataKinds.CommonColumns, ContactsContract.DataColumnsWithJoins' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:148:28 'static field PROTOCOL_JABBER: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:171:66 'static fun getBitmap(p0: ContentResolver!, p1: Uri!): Bitmap!' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/fossify/commons/interfaces/ItemMoveCallback.kt:23:40 'val adapterPosition: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/fossify/commons/interfaces/ItemMoveCallback.kt:23:64 'val adapterPosition: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/fossify/commons/models/SimpleContact.kt:68:38 'static fun compare(p0: String!, p1: String!): Boolean' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/fossify/commons/models/SimpleContact.kt:88:38 'static fun compare(p0: String!, p1: String!): Boolean' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/fossify/commons/models/contacts/Contact.kt:242:34 'static fun compare(p0: String!, p1: String!): Boolean' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/fossify/commons/models/contacts/Contact.kt:261:38 'static fun compare(p0: String!, p1: String!): Boolean' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/fossify/commons/views/FingerprintTab.kt:22:35 'constructor(): Handler' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/fossify/commons/views/MyRecyclerView.kt:20:37 'constructor(): Handler' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/fossify/commons/views/MyRecyclerView.kt:232:23 'val adapterPosition: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/fossify/commons/views/RenamePatternTab.kt:135:24 Java type mismatch: inferred type is 'Date?', but 'Date' was expected.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/fossify/commons/views/bottomactionmenu/BottomActionMenuItemPopup.kt:124:35 'val defaultDisplay: Display!' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/fossify/commons/views/bottomactionmenu/BottomActionMenuItemPopup.kt:124:50 'val width: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/fossify/commons/views/bottomactionmenu/BottomActionMenuView.kt:144:35 'val defaultDisplay: Display!' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/fossify/commons/views/bottomactionmenu/BottomActionMenuView.kt:144:50 'val width: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/plentysoftware/connect/ConnectJoinActivity.kt:253:32 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/plentysoftware/connect/ConnectJoinActivity.kt:266:32 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/plentysoftware/connect/FamilyContacts.kt:301:24 Unnecessary non-null assertion (!!) on a non-null receiver of type 'JsonObject'.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/plentysoftware/settings/ColourDialog.kt:54:13 'lateinit' is unnecessary: definitely initialized in constructors.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/plentysoftware/settings/ColourDialog.kt:55:13 'lateinit' is unnecessary: definitely initialized in constructors.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/plentysoftware/settings/ColourDialog.kt:56:13 'lateinit' is unnecessary: definitely initialized in constructors.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/plentysoftware/settings/ColourDialog.kt:57:13 'lateinit' is unnecessary: definitely initialized in constructors.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/plentysoftware/settings/ConnectPage.kt:211:37 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/plentysoftware/settings/PlentySettingsFile.kt:221:25 'when' expression over a subject of type 'Any?' is not exhaustive. Add a 'null' or 'else' branch.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/plentysoftware/settings/PlentySettingsScreen.kt:483:30 'var isChecked: Boolean' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/plentysoftware/settings/PlentySettingsScreen.kt:543:13 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/plentysoftware/share/PlentyEverything.kt:590:26 'var isChecked: Boolean' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/plentysoftware/share/PlentyTransferActivity.kt:333:52 Condition is always 'true'.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/plentysoftware/sync/SyncCore.kt:284:33 Unnecessary non-null assertion (!!) on a non-null receiver of type 'Pair<String, FileRef>'.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/plentysoftware/theme/PlentyRegion.kt:84:45 'constructor(p0: String!, p1: String!): Locale' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/plentysoftware/ui/PlentyUi.kt:390:30 'var isChecked: Boolean' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/plentysoftware/welcome/PlentyWelcome.kt:155:16 'var statusBarColor: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/plentysoftware/welcome/PlentyWelcome.kt:156:16 'var navigationBarColor: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/plentysoftware/welcome/PlentyWelcome.kt:344:20 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/plentysoftware/welcome/PlentyWelcome.kt:366:32 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-weather/plenty-weather/plenty-apps/commons/src/main/kotlin/org/plentysoftware/welcome/PlentyWelcome.kt:426:32 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.

> Task :plenty-apps:commons:compileDebugJavaWithJavac
> Task :plenty-apps:commons:compressDebugJavaRes
> Task :plenty-apps:commons:bundleLibCompileToJarDebug
> Task :plenty-apps:commons:bundleLibRuntimeToJarDebug
> Task :plenty-apps:commons:bundleLibRuntimeToDirDebug
> Task :plenty-apps:commons:compileReleaseJavaWithJavac
> Task :plenty-apps:commons:mergeReleaseGeneratedProguardFiles
> Task :plenty-apps:commons:exportReleaseConsumerProguardFiles
> Task :plenty-apps:commons:compressReleaseJavaRes
> Task :plenty-apps:commons:bundleLibCompileToJarRelease
> Task :plenty-apps:commons:bundleLibRuntimeToJarRelease

> Task :app:compileFossDebugKotlin
w: file:///home/runner/work/plenty-weather/plenty-weather/app/src/main/kotlin/org/plentysoftware/weather/Bom.kt:214:45 'when' expression over a subject of type 'Any?' is not exhaustive. Add a 'null' or 'else' branch.
w: file:///home/runner/work/plenty-weather/plenty-weather/app/src/main/kotlin/org/plentysoftware/weather/PlaceAdder.kt:56:18 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-weather/plenty-weather/app/src/main/kotlin/org/plentysoftware/weather/RadarPanel.kt:58:13 'lateinit' is unnecessary: definitely initialized in constructors.
w: file:///home/runner/work/plenty-weather/plenty-weather/app/src/main/kotlin/org/plentysoftware/weather/RadarPanel.kt:142:16 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.

> Task :app:compileFossReleaseKotlin
w: file:///home/runner/work/plenty-weather/plenty-weather/app/src/main/kotlin/org/plentysoftware/weather/Bom.kt:214:45 'when' expression over a subject of type 'Any?' is not exhaustive. Add a 'null' or 'else' branch.
w: file:///home/runner/work/plenty-weather/plenty-weather/app/src/main/kotlin/org/plentysoftware/weather/PlaceAdder.kt:56:18 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-weather/plenty-weather/app/src/main/kotlin/org/plentysoftware/weather/RadarPanel.kt:58:13 'lateinit' is unnecessary: definitely initialized in constructors.
w: file:///home/runner/work/plenty-weather/plenty-weather/app/src/main/kotlin/org/plentysoftware/weather/RadarPanel.kt:142:16 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.

> Task :app:compileFossDebugJavaWithJavac
> Task :app:compressFossDebugJavaRes
> Task :app:mergeFossDebugJavaResource
> Task :app:dexBuilderFossDebug
> Task :app:bundleFossDebugClassesToCompileJar
> Task :app:bundleFossDebugClassesToRuntimeJar
> Task :app:mergeProjectDexFossDebug
> Task :app:compileFossReleaseJavaWithJavac
> Task :app:mergeFossReleaseGeneratedProguardFiles
> Task :app:compressFossReleaseJavaRes
> Task :app:mergeFossReleaseJavaResource

> Task :app:compileFossDebugUnitTestKotlin FAILED
e: file:///home/runner/work/plenty-weather/plenty-weather/app/src/test/kotlin/org/plentysoftware/weather/RoundTest.kt:23:117 No value passed for parameter 'short'.
e: file:///home/runner/work/plenty-weather/plenty-weather/app/src/test/kotlin/org/plentysoftware/weather/RoundTest.kt:23:117 No value passed for parameter 'text'.
e: file:///home/runner/work/plenty-weather/plenty-weather/app/src/test/kotlin/org/plentysoftware/weather/RoundTest.kt:23:117 No value passed for parameter 'source'.

> Task :app:expandFossReleaseArtProfileWildcards
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/build-1796546020206.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-weather/plenty-weather/build/reports/problems/problems-report.html

FAILURE: Build failed with an exception.

* What went wrong:
Execution failed for task ':app:compileFossDebugUnitTestKotlin' (registered by plugin 'com.android.internal.application').
> A failure occurred while executing org.jetbrains.kotlin.compilerRunner.btapi.BuildToolsApiCompilationWork
   > Kotlin compiler: NO_VALUE_FOR_PARAMETER
       Kotlin compiler error
         No value passed for parameter 'short'.
         Location: /home/runner/work/plenty-weather/plenty-weather/app/src/test/kotlin/org/plentysoftware/weather/RoundTest.kt:23

* Try:
> Run with --stacktrace option to get the stack trace.
> Run with --info or --debug option to get more log output.
> Run with --scan to get full insights from a Build Scan (powered by Develocity).
> Get more help at https://help.gradle.org.

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD FAILED in 3m 21s
127 actionable tasks: 127 executed
```
