//! The people of Tidebreakers. All of them come from the same program: this table says how they differ.
//! A new person needs a new row here, and new shapes only where hair or clothes are really different.
use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq)]
pub enum Hair {
    /// Swept back into a high tail.
    Tail,
    /// Cut at the jaw.
    Bob,
    /// Loose, down to the waist, with a straight fringe.
    Long,
}

/// How the finished face is pushed and pulled. All is 1 for Maren, and `longer` and `apart` are 0.
/// Colours and hair alone don't make another person. The bones of the face do.
pub struct Form {
    pub cheek: f32,    // Width at the cheekbones,
    pub jaw: f32,      // at the corner of the jaw,
    pub chin: f32,     // and at the chin.
    pub longer: f32,   // How much lower the chin is, in head units.
    pub eye: [f32; 2], // Width and height of the eyes,
    pub apart: f32,    // and how far they move to the sides.
    pub nose: f32,
    pub mouth: f32,
    pub neck: f32,
}

pub struct Person {
    pub name: &'static str,
    // Colours of the clothes.
    pub main: u32,
    pub dark: u32,
    pub deep: u32,
    pub pale: u32,
    pub glow: u32,
    pub panel: u32, // The lighter parts of the suit.
    // Hair, from light to dark, its ends, and its shine.
    pub hair: Hair,
    pub light: u32,
    pub middle: u32,
    pub root: u32,
    pub under: u32,
    pub tip: u32,
    pub shine: u32,
    // The face. 1 is Maren's.
    pub skin: u32,
    pub brow: [u32; 2],
    pub brow_wide: f32,
    pub jaw: f32,
    pub nose: f32,
    pub lips: f32,
    pub lid: f32, // How far the eye is open.
    pub tilt: f32,
    pub form: Form,
    // The body: metres that are added to the chest and shoulders, and to arms and legs.
    pub broad: f32,
    pub limb: f32,
    // The clothes.
    pub number: &'static str,
    pub sleeves: bool,
    pub collar: f32, // How high it is, and 0 for none.
    pub open: f32,   // How wide the jacket is open.
    pub across: f32, // How far the coat reaches around her,
    pub long: f32,   // and how far down.
}

const MAREN: Person = Person {
    name: "keeper",
    main: 0xf78f16,
    dark: 0x27345c,
    deep: 0x1a2242,
    pale: 0xf6f1e6,
    glow: 0x45c3cf,
    panel: 0x3d5288,
    hair: Hair::Tail,
    light: 0xcdd9f0,
    middle: 0xaebfe2,
    root: 0x8b9dca,
    under: 0x8492c0,
    tip: 0x45c3cf,
    shine: 0xf3f8ff,
    skin: 0xffe2d0,
    brow: [0x7f95b8, 0x566a92],
    brow_wide: 1.0,
    jaw: 1.0,
    nose: 1.0,
    lips: 1.0,
    lid: 1.0,
    tilt: 0.07,
    form: Form {
        cheek: 1.0,
        jaw: 1.0,
        chin: 1.0,
        longer: 0.0,
        eye: [1.0, 1.0],
        apart: 0.0,
        nose: 1.0,
        mouth: 1.0,
        neck: 1.0,
    },
    broad: 0.0,
    limb: 0.0,
    number: "07",
    sleeves: true,
    collar: 1.0,
    open: 1.0,
    across: 0.98,
    long: 1.0,
};

/// The heavy gunner: broad, strong arms, short copper hair.
const BERIT: Person = Person {
    name: "berit",
    main: 0x2f7a66,
    dark: 0x33363f,
    deep: 0x1f2128,
    pale: 0xf1e7d2,
    glow: 0xf08a3c,
    panel: 0x4b505c,
    hair: Hair::Bob,
    light: 0xe07a45,
    middle: 0xc25a31,
    root: 0x94402a,
    under: 0x7c3526,
    tip: 0xe98d4e,
    shine: 0xffd9a8,
    skin: 0xd39a74,
    brow: [0x8a4028, 0x5e2a1e],
    brow_wide: 1.35,
    jaw: 1.09,
    nose: 1.12,
    lips: 1.25,
    lid: 0.88,
    tilt: 0.02,
    form: Form {
        cheek: 1.05,
        jaw: 1.13,
        chin: 1.50,
        longer: -0.01,
        eye: [0.90, 0.88],
        apart: 0.012,
        nose: 1.32,
        mouth: 1.30,
        neck: 1.12,
    },
    broad: 0.008,
    limb: 0.0045,
    number: "12",
    sleeves: false,
    collar: 0.0,
    open: 0.45,
    across: 0.98,
    long: 0.46,
};

/// The storm caller: slim, a long pale coat, loose dark hair.
const IONE: Person = Person {
    name: "ione",
    main: 0xe6e3f0,
    dark: 0x43315f,
    deep: 0x281d3d,
    pale: 0xc9a8ff,
    glow: 0xb06cff,
    panel: 0x5d4882,
    hair: Hair::Long,
    light: 0x5b5c8c,
    middle: 0x43446e,
    root: 0x313152,
    under: 0x292944,
    tip: 0x9a6cf0,
    shine: 0xb9c4f5,
    skin: 0xffe8de,
    brow: [0x55547c, 0x34345a],
    brow_wide: 0.80,
    jaw: 0.97,
    nose: 0.95,
    lips: 0.95,
    lid: 0.92,
    tilt: 0.14,
    form: Form {
        cheek: 0.96,
        jaw: 0.90,
        chin: 0.84,
        longer: 0.075,
        eye: [1.10, 0.86],
        apart: 0.0,
        nose: 0.86,
        mouth: 0.84,
        neck: 0.95,
    },
    broad: -0.002,
    limb: -0.0008,
    number: "31",
    sleeves: true,
    collar: 1.22,
    open: 0.62,
    across: 1.16,
    long: 1.34,
};

pub const PEOPLE: [&Person; 3] = [&MAREN, &BERIT, &IONE];

static NOW: OnceLock<&'static Person> = OnceLock::new();

/// One run of the program makes one person, because many tables are made only once.
pub fn choose(name: &str) {
    let one = PEOPLE
        .iter()
        .find(|p| p.name == name)
        .expect("no such person");
    let _ = NOW.set(one);
}

pub fn who() -> &'static Person {
    NOW.get_or_init(|| &MAREN)
}
