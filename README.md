# (Outdated README)The Finals Sprint Toggle

A lightweight Windows background application that provides "The Finals"-style sprint toggle behavior for any game.

## What It Does

This program implements a specific sprint toggle behavior where:

- **Shift key toggles sprint ON but never OFF** - Unlike normal toggle sprint that alternates between on/off, this only turns sprint on when you press Shift while moving
- **Movement keys control sprint state** - Sprint automatically turns off when you stop pressing movement keys (W, A, S, D)
- **Sustained by movement** - If you're holding W and start holding D, then release W, you continue sprinting as long as D is held
- **No accidental sprint cancellation** - Spam-pressing Shift while moving won't cancel sprint

## How to Use

1. **Set your game to "Sprint Hold" mode** - This is important! The program simulates holding the sprint key for you
2. **Run the program** - Either double-click the executable or run from command line
3. **The program runs in background** - You'll see a message confirming the hook is installed
4. **Play normally** - Press Shift while moving to start sprinting, release movement keys to stop sprinting

## Controls

- **W, A, S, D** - Movement keys (tracked by the program)
- **Shift** - Sprint toggle (intercepted by the program)
- **Ctrl+C** - Quit the program (when run from command line)

## Building from Source

Requirements:
- Rust (latest stable)
- Windows

```bash
# Build debug version
cargo build

# Build optimized release version
cargo build --release
```

The executable will be created at `target/release/keyboard_macro.exe`

## How It Works

The program uses Windows low-level keyboard hooks to:

1. Monitor all keyboard input globally
2. Track the state of movement keys (W, A, S, D)
3. Intercept Shift key presses to prevent game conflicts
4. Simulate holding the sprint key when sprint conditions are met
5. Automatically release the sprint key when movement stops

## Safety Notes

- The program only monitors keyboard input and simulates sprint key presses
- It interceptts Shift key presses to prevent conflicts with game settings
- No game files are modified
- Works with any game that supports "sprint hold" mode

## Troubleshooting

**Program doesn't seem to work:**
- Make sure you set the in-game sprint setting to "Hold to Sprint" (not toggle)
- Run as Administrator if the program doesn't work with certain games
- Check that Windows isn't blocking the executable due to security settings

**Sprint doesn't activate:**
- Ensure you're pressing Shift while already holding a movement key
- Check that the movement keys are W, A, S, D (other keys aren't tracked)

## Technical Details

- Written in Rust for performance and memory safety
- Uses Windows API for low-level keyboard hooks
- Thread-safe global state management
- Minimal CPU usage when idle
- Small memory footprint (~1-2 MB)