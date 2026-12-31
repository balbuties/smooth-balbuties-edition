# Smooth, changed by Balbuties

Based on Smooth 0.5.0 (commit 54532c4) from https://github.com/fursonek/smooth, changed on 26 December 2026.
Licence: GPL-3.0, like the original (see LICENSE). If you share this program, share this source code with it.

## Changed

- Wi-Fi: networks that only take WPA3 get a WPA3 profile. Before, they always got a WPA2 one.
- Wi-Fi: new networks that need a user name, like eduroam, open the Windows Wi-Fi settings instead of asking only for a password.
- Clipboard history is off until you switch it on (Settings, Privacy).
- The saved clipboard list is encrypted by Windows for your account (stash.dat). An old readable stash.json is taken over
  and deleted. Copied pictures are still ordinary files.
- Looking for updates is off by default, and this copy never replaces itself with the original. It opens the release page instead.
- A "Show desktop" button for the bar (Settings, Bar): one click shows the desktop, another brings the windows back.
- The bar starts with internet traffic, memory, processor, status, pill, apps and "Show desktop". AI limits is off until you add it. An unchanged original bar becomes this one once.
- Dark theme and snappy movement from the start.
- Windows 10: the memory and "Hide from the bar" icons, which its icon font lacks, are drawn with the closest ones it has. The idea is from uqruu8 (https://github.com/fursonek/smooth/pull/99).
- Free placement: islands can be dragged anywhere along the bar, the pill too, and stay there.
- The traffic panel lists which apps use the internet. Windows asks for permission once (the group "Performance Log Users"). How it reads them comes from the Smooth Bocchita Edition of bocchitaa; the first version was based on an idea of Querido-Fue (https://github.com/fursonek/smooth/pull/838).
- A "Put Reze to sleep" button for the bar, off until you add it. It is for Balbuties' own voice assistant and does nothing without her.
- A "Turn off Smooth" button at the bottom of Quick settings. The Windows taskbar comes back.
- Game mode, and numbers over games (FPS, graphics card, processor, memory). Both are by bocchitaa, from the Smooth Bocchita Edition (https://github.com/bocchitaa/Smooth-Bocchita-Edition), (C) 2026 bocchita, GPL-3.0. Added here: Reze, Ollama, LiteWall, Avro Keyboard, controllers and spacedesk are never closed, and copies of Smooth without the game button keep their bar.
- 31 December 2026: the FPS over a game are the frames of the game itself, no longer those of a live wallpaper or an overlay, and the load of the processor is counted as in Task Manager. This is the fourth build of the Smooth Bocchita Edition (bocchita-v1.1). Changed here: the numbers only show while game mode is on.
- A button for screenshots and copies next to "Show desktop": a click opens the list of what you copied, pictures included, and a right click takes a screenshot.
- 31 December 2026: AI limits come from T3 Code, Codex, and files or addresses of your own. Smooth no longer connects to other programs for them.
