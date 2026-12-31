//! Models that have a picture of their own, for the list in `docs/headphones.md`.
//! The program itself doesn't need it, so none of it gets into the exe.
//!
//! A test asks `models.rs` about every name, so the list can't promise a picture that isn't there.

use crate::looks::{self as art, Look};

pub struct Brand {
    pub name: &'static str,
    pub models: &'static [(&'static Look, &'static [&'static str])],
}

pub const BRANDS: &[Brand] = &[
    Brand {
        name: "Samsung",
        models: &[
            (&art::BUDS4_PRO, &["Galaxy Buds4 Pro"]),
            (&art::BUDS4, &["Galaxy Buds4"]),
            (&art::BUDS3_PRO, &["Galaxy Buds3 Pro"]),
            (&art::BUDS3, &["Galaxy Buds3"]),
            (&art::BUDS3_FE, &["Galaxy Buds3 FE"]),
            (&art::BUDS2_PRO, &["Galaxy Buds2 Pro"]),
            (&art::BUDS2, &["Galaxy Buds2"]),
            (&art::BUDS_FE, &["Galaxy Buds FE", "Galaxy Buds Core"]),
            (&art::BUDS_PRO, &["Galaxy Buds Pro"]),
            (&art::BUDS_LIVE, &["Galaxy Buds Live"]),
            (&art::BUDS, &["Galaxy Buds+", "Galaxy Buds (2019)"]),
        ],
    },
    Brand {
        name: "Apple",
        models: &[
            (&art::AIRPODS_PRO_3, &["AirPods Pro 3"]),
            (&art::AIRPODS_PRO, &["AirPods Pro 2", "AirPods Pro"]),
            (&art::AIRPODS_4, &["AirPods 4"]),
            (&art::AIRPODS_3, &["AirPods 3"]),
            (&art::AIRPODS, &["AirPods 2", "AirPods (2016)"]),
            (&art::AIRPODS_MAX, &["AirPods Max"]),
        ],
    },
    Brand {
        name: "Beats",
        models: &[
            (&art::BEATS_STUDIO_BUDS, &["Beats Studio Buds", "Beats Studio Buds +"]),
            (&art::BEATS_SOLO_BUDS, &["Beats Solo Buds"]),
            (&art::BEATS_FIT_PRO, &["Beats Fit Pro", "Powerbeats Fit"]),
            (&art::POWERBEATS, &["Powerbeats Pro", "Powerbeats Pro 2"]),
            (&art::BEATS_SOLO, &["Beats Solo 4", "Beats Solo3"]),
            (&art::BEATS_STUDIO, &["Beats Studio Pro", "Beats Studio3"]),
        ],
    },
    Brand {
        name: "Sony",
        models: &[
            (&art::WF_XM6, &["Sony WF-1000XM6"]),
            (&art::WF_XM5, &["Sony WF-1000XM5"]),
            (&art::WF_XM4, &["Sony WF-1000XM4"]),
            (&art::WF_XM3, &["Sony WF-1000XM3"]),
            (&art::WF_C, &["Sony WF-C500", "Sony WF-C700N", "Sony WF-C710N"]),
            (&art::LINKBUDS, &["Sony LinkBuds", "Sony LinkBuds Open"]),
            (&art::LINKBUDS_S, &["Sony LinkBuds S"]),
            (&art::LINKBUDS_FIT, &["Sony LinkBuds Fit"]),
            (&art::LINKBUDS_CLIP, &["Sony LinkBuds Clip"]),
            (&art::WH_XM6, &["Sony WH-1000XM6"]),
            (&art::WH_XM5, &["Sony WH-1000XM5"]),
            (&art::WH_XM4, &["Sony WH-1000XM4", "Sony WH-1000XM3"]),
            (&art::WH_CH720, &["Sony WH-CH720N"]),
            (&art::WH_CH520, &["Sony WH-CH520"]),
            (&art::ULT_WEAR, &["Sony ULT WEAR"]),
        ],
    },
    Brand {
        name: "Google",
        models: &[
            (&art::PIXEL_BUDS_PRO, &["Pixel Buds Pro 2", "Pixel Buds Pro"]),
            (&art::PIXEL_BUDS, &["Pixel Buds 2a", "Pixel Buds A-Series"]),
        ],
    },
    Brand {
        name: "Nothing, CMF",
        models: &[
            (&art::NOTHING_EAR, &["Nothing Ear (3)", "Nothing Ear", "Nothing Ear (2)", "Nothing ear (1)"]),
            (&art::NOTHING_A, &["Nothing Ear (a)"]),
            (&art::NOTHING_OPEN, &["Nothing Ear (open)"]),
            (&art::NOTHING_HEADPHONE, &["Nothing Headphone (1)"]),
            (&art::CMF_BUDS, &["CMF Buds", "CMF Buds Pro 2"]),
            (&art::CMF_PRO, &["CMF Buds Pro"]),
            (&art::CMF_HEADPHONE, &["CMF Headphone Pro"]),
        ],
    },
    Brand {
        name: "JBL",
        models: &[
            (&art::JBL_TOUR_PRO, &["JBL Tour Pro 3"]),
            (&art::JBL_SCREEN, &["JBL Live Beam 3"]),
            (&art::JBL_FLEX, &["JBL Live Flex", "JBL Tune Flex", "JBL Wave Flex", "JBL Vibe Flex"]),
            (&art::JBL_BEAM, &["JBL Tune Beam", "JBL Wave Beam", "JBL Vibe Beam"]),
            (&art::JBL_BUDS, &["JBL Tune Buds"]),
            (&art::JBL_WAVE_BUDS, &["JBL Wave Buds", "JBL Vibe Buds"]),
            (&art::JBL_LIVE_BUDS, &["JBL Live Buds 3"]),
            (&art::JBL_TOUR_ONE, &["JBL Tour One M3", "JBL Tour One M2"]),
            (&art::JBL_LIVE, &["JBL Live 770NC", "JBL Live 670NC"]),
            (&art::JBL_TUNE, &["JBL Tune 770NC", "JBL Tune 720BT", "JBL Tune 520BT", "JBL Tune 510BT"]),
            (&art::JBL_QUANTUM, &["JBL Quantum 910", "JBL Quantum 810"]),
        ],
    },
    Brand {
        name: "Bose",
        models: &[
            (&art::BOSE_EARBUDS, &["Bose QC Ultra Earbuds", "Bose QC Earbuds II"]),
            (&art::BOSE_OPEN, &["Bose Ultra Open Earbuds"]),
            (&art::BOSE_ULTRA, &["Bose QC Ultra Headphones"]),
            (&art::BOSE_QC, &["Bose QuietComfort Headphones", "Bose QC45", "Bose QC35"]),
            (&art::BOSE_700, &["Bose NC 700 Headphones"]),
        ],
    },
    Brand {
        name: "Sennheiser",
        models: &[
            (&art::MOMENTUM_BUDS, &["MOMENTUM True Wireless 4", "MOMENTUM True Wireless 3"]),
            (&art::MOMENTUM, &["MOMENTUM 4"]),
            (&art::ACCENTUM, &["ACCENTUM", "ACCENTUM Plus"]),
        ],
    },
    Brand {
        name: "Marshall",
        models: &[
            (&art::MARSHALL_MAJOR, &["Marshall Major V", "Marshall Major IV"]),
            (&art::MARSHALL_MONITOR, &["Marshall Monitor III", "Marshall Monitor II"]),
            (&art::MARSHALL_MOTIF, &["Marshall Motif II", "Marshall Motif"]),
            (&art::MARSHALL_MINOR, &["Marshall Minor IV", "Marshall Minor III"]),
        ],
    },
    Brand {
        name: "Soundcore",
        models: &[
            (&art::SOUNDCORE, &["Soundcore Liberty 4 NC", "Soundcore Liberty 4", "Soundcore P40i"]),
            (&art::SOUNDCORE_A, &["Soundcore Space A40"]),
            (&art::AEROFIT, &["Soundcore AeroFit"]),
            (&art::SPACE_ONE, &["Soundcore Space One"]),
            (&art::LIFE_Q, &["Soundcore Life Q30", "Soundcore Life Q35"]),
        ],
    },
    Brand {
        name: "Huawei",
        models: &[
            (&art::FREEBUDS_PRO, &["HUAWEI FreeBuds Pro 4", "HUAWEI FreeBuds Pro 3", "HUAWEI FreeBuds Pro 2"]),
            (&art::FREEBUDS_5, &["HUAWEI FreeBuds 5"]),
            (&art::FREECLIP, &["HUAWEI FreeClip"]),
            (&art::FREECLIP_2, &["HUAWEI FreeClip 2"]),
        ],
    },
    Brand {
        name: "Xiaomi, OnePlus, OPPO, realme",
        models: &[
            (&art::REDMI_BUDS, &["Redmi Buds 6 Pro", "Redmi Buds 5 Pro"]),
            (&art::XIAOMI_BUDS, &["Xiaomi Buds 5"]),
            (&art::ONEPLUS_PRO, &["OnePlus Buds Pro 3"]),
            (&art::ONEPLUS_PRO_2, &["OnePlus Buds Pro 2"]),
            (&art::PEBBLE_BUDS, &["OnePlus Buds 4", "OPPO Enco Air4"]),
            (&art::REALME_AIR, &["realme Buds Air7"]),
        ],
    },
    Brand {
        name: "Jabra, Technics, EarFun, Skullcandy",
        models: &[
            (&art::JABRA_ELITE, &["Jabra Elite 10", "Jabra Elite 8 Active"]),
            (&art::TECHNICS, &["Technics EAH-AZ100", "Technics EAH-AZ80", "Technics EAH-AZ60"]),
            (&art::EARFUN, &["EarFun Air Pro 4"]),
            (&art::DIME, &["Skullcandy Dime"]),
            (&art::DIME_EVO, &["Dime Evo"]),
            (&art::CRUSHER, &["Skullcandy Crusher Evo"]),
        ],
    },
    Brand {
        name: "Shokz",
        models: &[
            (&art::OPENRUN, &["OpenRun by Shokz", "OpenRun Pro by Shokz", "OpenRun Pro 2 by Shokz"]),
            (&art::OPEN_HOOK, &["OpenFit by Shokz", "OpenFit 2 by Shokz"]),
        ],
    },
    Brand {
        name: "SteelSeries, Razer, HyperX, Logitech",
        models: &[
            (&art::ARCTIS, &["Arctis Nova Pro Wireless", "Arctis Nova 7", "Arctis Nova 5"]),
            (&art::GAMEBUDS, &["Arctis GameBuds"]),
            (&art::BLACKSHARK, &["Razer BlackShark V2 Pro"]),
            (&art::BARRACUDA, &["Razer Barracuda X"]),
            (&art::CLOUD, &["HyperX Cloud III S"]),
            (&art::G_PRO, &["Logitech G PRO X 2"]),
            (&art::G435, &["Logitech G435"]),
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::recognize;

    /// Apple tells the generation only by the number.
    fn product(name: &str) -> Option<u16> {
        let ids = [
            ("AirPods Pro 3", 0x2027),
            ("AirPods Pro 2", 0x2014),
            ("AirPods Pro", 0x200E),
            ("AirPods 4", 0x2019),
            ("AirPods 3", 0x2013),
            ("AirPods 2", 0x200F),
            ("AirPods (2016)", 0x2002),
        ];
        ids.iter().find(|i| i.0 == name).map(|i| i.1)
    }

    #[test]
    fn every_promised_picture_is_shown() {
        for (look, names) in BRANDS.iter().flat_map(|b| b.models) {
            for name in *names {
                assert_eq!(recognize(name, 0, product(name)).unwrap().look, *look, "{name}");
            }
        }
    }

    #[test]
    fn every_picture_is_in_the_list() {
        let common = [&art::BEAN, &art::STEM, &art::OVER_EAR];
        for look in art::ALL.iter().filter(|l| !common.contains(l)) {
            assert!(BRANDS.iter().flat_map(|b| b.models).any(|m| m.0 == *look), "{} is nowhere", look.name);
        }
    }
}
