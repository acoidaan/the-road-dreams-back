// build.rs also uses this file, for the program on windows

/// size of the picture of the window, in pixels
pub const ICON: usize = 32;

/// the moon with its eye open, four numbers for each pixel
pub fn icon() -> Vec<u8> {
    let middle = ICON as f32 / 2.0;
    let paint = |i: usize| {
        let x = (i % ICON) as f32 + 0.5 - middle;
        let y = (i / ICON) as f32 + 0.5 - middle;
        // the lids are two big circles
        let open = x.hypot(y.abs() + 9.0) < 14.5;
        let color: u32 = match x.hypot(y) {
            far if far > 14.5 => return [0; 4],
            far if open && far < 2.0 => 0x0010_0E14,
            far if open && far < 4.6 => 0x00B0_2C2C,
            _ if open => 0x00E8_E4D8,
            _ => 0x00C8_8A3A,
        };
        let [_, red, green, blue] = color.to_be_bytes();
        [red, green, blue, 255]
    };
    (0..ICON * ICON).flat_map(paint).collect()
}
