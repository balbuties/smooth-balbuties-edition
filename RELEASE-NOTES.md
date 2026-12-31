Fifth release of the Balbuties Edition, a changed copy of [Smooth 0.5.0 by fursonek](https://github.com/fursonek/smooth).

**Download `smooth.exe` below and open it.** It replaces the Windows taskbar while it runs. To only try it, run `smooth.exe --try`.

**Changed**
- AI limits come from T3 Code, Codex, and files or addresses of your own. Smooth no longer connects to other programs for them.

**Fixed in the release before**
- The FPS over a game are now the frames of the game itself. Before, a live wallpaper or an overlay counted too. Windows asks for permission once (*Settings > General*), the same as for the list of apps that use the internet; after that, sign out and in again once. Games that use OpenGL, and some that use Vulkan, show no FPS.
- The numbers over games go away when you turn game mode off. **If you used them without game mode, turn game mode on to see them.**
- The load of the processor over a game is counted as in Task Manager.

The FPS fix comes from the [Smooth Bocchita Edition](https://github.com/bocchitaa/Smooth-Bocchita-Edition) by bocchitaa, like game mode itself. Thank you!

**To update:** turn off the running Smooth (quick settings, **Turn off Smooth**), then replace the old `smooth.exe`. Your settings stay.

Windows may show "Windows protected your PC", because the file is not signed: **More info**, then **Run anyway**.
To bring the normal taskbar back: quick settings, **Turn off Smooth**.

Made for Windows 11 (64-bit). The numbers and game mode have not been tried with many games yet. It should also run on Windows 10, but this edition has not been tried there.
The file is built by GitHub from the code of this release. Licence: GPL-3.0.
