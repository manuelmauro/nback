/// Whether this is a phone build (Android or iOS): played by touch, with
/// no keyboard shortcuts to show and no Quit button (phones leave apps with
/// the system's gestures).
pub const PHONE: bool = cfg!(any(target_os = "android", target_os = "ios"));

/// Reference design resolution. All `Val::Px` values in UI are authored for this size.
/// At runtime the window's scale factor is adjusted so the UI scales uniformly.
pub const REF_WIDTH: f32 = 720.0;
pub const REF_HEIGHT: f32 = 1280.0;

// tile grid
pub const TILE_SIZE: f32 = 100.0;
pub const TILE_SPACING: f32 = 10.0;
/// Distance between the centers of neighboring grid cells.
pub const CELL_PITCH: f32 = TILE_SIZE + TILE_SPACING;
/// Inner edge length of the square arena around the 3×3 grid.
pub const ARENA_SIZE: f32 = 3.0 * TILE_SIZE + 4.0 * TILE_SPACING;
pub const WALL_THICKNESS: f32 = 4.0;
