// build.rs also uses this file, for the program on windows

/// size of the picture of the window, in pixels
pub const ICON: usize = 32;

/// from the shadow of the moon to its light
const MOON: [u32; 4] = [0x005A_3418, 0x008E_5C24, 0x00C8_8A3A, 0x00EE_C070];
/// which pixels change first from one color to the next
const DITHER: [[f32; 4]; 4] = [
    [0.0, 8.0, 2.0, 10.0],
    [12.0, 4.0, 14.0, 6.0],
    [3.0, 11.0, 1.0, 9.0],
    [15.0, 7.0, 13.0, 5.0],
];

/// the moon with its eye open, four numbers for each pixel
pub fn icon() -> Vec<u8> {
    let middle = ICON as f32 / 2.0;
    let paint = |i: usize| {
        let (column, row) = (i % ICON, i / ICON);
        let x = column as f32 + 0.5 - middle;
        let y = row as f32 + 0.5 - middle;
        // the lids are two big circles
        let lid = x.hypot(y.abs() + 8.2);
        let color = match x.hypot(y) {
            far if far > 15.5 => return [0; 4],
            _ if lid > 16.9 => {
                // the light comes from the left
                let light = 0.5 - (x * 0.6 + y * 0.8) / 31.0;
                let dither = (DITHER[row % 4][column % 4] + 0.5) / 16.0;
                MOON[(light * 3.2 + dither - 0.7).clamp(0.0, 3.0) as usize]
            }
            _ if lid > 15.6 => 0x002A_140C,
            _ if (column, row) == (15, 14) => 0x00E8_E4D8,
            far if far < 2.6 || (5.6..6.3).contains(&far) => 0x0010_0E14,
            far if far < 5.6 && x.hypot(y - 2.6) < 2.6 => 0x00D8_502E,
            far if far < 5.6 => 0x008C_1E24,
            // the shadow of the lid
            _ if y < 0.0 && lid > 13.4 => 0x00A8_A08C,
            far if far < 11.0 => 0x00F0_ECDC,
            _ => 0x00C9_A9A0,
        };
        let [_, red, green, blue] = u32::to_be_bytes(color);
        [red, green, blue, 255]
    };
    (0..ICON * ICON).flat_map(paint).collect()
}
