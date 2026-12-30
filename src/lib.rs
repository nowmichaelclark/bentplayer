//! The scene player of Bent Fables: what a program needs to play a scene
//! from its files (`plan/format.md` in the Bent Fables repo). It reads a
//! scene and its rigs and pictures (`stage::Stage::load`), draws the frame
//! of any time (`Stage::draw`, `grain::Grain`), and makes the scene's music
//! with Ballad Falls' core (`music`). The `bent` app and Broken Friends use it.

pub mod anim;
pub mod camera;
pub mod format;
pub mod grain;
pub mod music;
pub mod stage;
