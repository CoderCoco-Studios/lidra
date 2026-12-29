# A Lidra program inside an Android app

A trial for the [phones design](../../intent/phones/phones-design.md), made to throw away.

`examples/todo_screen.lid`, unchanged, ran in an emulated Android 11 phone. Its views were real controls of Google's Material library, made by about 60
lines of Java from the messages that the page takes. A task typed there was saved in the app's private folder.

| Asked | Found |
|---|---|
| Does the generated C build with Android's own Clang? | Yes, with one change: Android has no `pthread_cond_clockwait` before version 11 |
| Does it need Gradle? | No. `aapt2`, `javac`, `d8`, `zipalign` and `apksigner` make the app in under a minute |
| How large is it? | 7.5 MB, for Intel and ARM phones together, with no unused code taken out. The program is 0.8 MB for each |
| Which phone runs it? | One emulated phone without a hardware accelerator. No real phone was tried |

One letter of four typed fast was lost ("Mlk" for "Milk"), since this trial puts the program's text back while the person types. The page keeps the field's text until
the program has answered the last letter (PAGE-013), and the layer must as well. The rows were not laid out by Lidra's rules either: that is the shared part's work.

`get.py` fetches the library, and `make.sh` builds the app. The C beside it was the program's own, with `open_layer`, `send_layer` and `has_layer` calling Java.
The light emulator image draws nothing until `adb shell setprop debug.hwui.drawing_enabled 1`.
