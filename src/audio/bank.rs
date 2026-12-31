//! Immutable interleaved signed PCM. No file or decoder work during play.
pub(super) type Clip = &'static [u8];
macro_rules! clip {
    ($name:literal) => {
        include_bytes!(concat!("../../assets/sound/", $name, ".pcm"))
    };
}
macro_rules! samples{
    ($($id:ident $name:literal),+) => {
        $(pub(super) const $id: Clip = clip!($name);)+
    };
}
samples!(
    ALARM "alarm", RALLY "rally", LOSS "loss", SWING "swing", STEEL "steel",
    THUMP "thump", SPARK "spark", ICE "ice", FLAME "flame", CHIME "chime",
    FALL "fall", VALE "vale", BROOK "brook"
);
pub(super) const MUSIC: Clip = include_bytes!("../../assets/theme.pcm");
pub(super) const GRASS: [Clip; 6] = [
    clip!("step0"),
    clip!("step1"),
    clip!("step2"),
    clip!("step3"),
    clip!("step4"),
    clip!("step5"),
];
pub(super) const STONE: [Clip; 3] = [clip!("step6"), clip!("step7"), clip!("step8")];
pub(super) const WATER: [Clip; 4] = [
    clip!("water0"),
    clip!("water1"),
    clip!("water2"),
    clip!("water3"),
];

#[inline]
pub(super) fn read(data: Clip, i: usize) -> f32 {
    i16::from_le_bytes([data[2 * i], data[2 * i + 1]]) as f32 / 32768.
}
#[inline]
pub(super) fn sample(data: Clip, t: f32) -> f32 {
    if t < 0. {
        return 0.;
    }
    let i = t as usize;
    if 2 * i + 3 >= data.len() {
        return 0.;
    }
    let x = read(data, i);
    x + (read(data, i + 1) - x) * (t - i as f32)
}
