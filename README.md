# Bent Player

The scene player of [Bent Fables](https://github.com/nowmichaelclark/bentfables).
It reads a scene file with its rigs and pictures, draws the frame of any
time, and makes the scene's music. It holds no pictures and no finished
scenes, so a game can link it without them.

Two programs use it:

- **Bent Fables**: the `bent` app, which makes and exports the scenes.
- **Broken Friends**: the game, for its cutscenes.

## How to use it

```toml
bentplayer = { git = "https://github.com/nowmichaelclark/bentplayer", rev = "<commit>" }
```

- `stage::Stage::load` reads a scene. `Stage::draw` draws the frame of a time.
- `grain::Grain` adds the paper grain.
- `music` makes the music with the audio core of Ballad Falls (`dlcore`).

## Rules

- The file formats are in `plan/format.md` of Bent Fables. A change to a
  format changes that page too, and old scenes must still play.
- The same files and seeds always make the same frames and the same sound.
- No pictures, videos or finished scenes in this repo. The test scene in
  `scenes/` has only plain shapes.
- Keep the dependencies few and light: a game builds them too.

Run the checks with `bash tools/check.sh`. CI runs the same ones.

The code came from Bent Fables at commit `a07dc0d9` (2026-12-30). Its
earlier history is there. Licence: MIT.
