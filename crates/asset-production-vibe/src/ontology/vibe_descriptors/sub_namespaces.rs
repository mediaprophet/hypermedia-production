//! Static SubNamespaceDescriptor table across all 84 ontology categories.
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::{function_count, functions_in};
use vibescript_abi::SubNamespaceDescriptor;

#[allow(long_running_const_eval)]
pub(super) static SUB_NAMESPACES: &[SubNamespaceDescriptor] = &[
    SubNamespaceDescriptor {
        name: "locus",
        sub_id: 1,
        functions: &functions_in::<{ function_count(1) }>(1),
    },
    SubNamespaceDescriptor {
        name: "manifold",
        sub_id: 2,
        functions: &functions_in::<{ function_count(2) }>(2),
    },
    SubNamespaceDescriptor {
        name: "surface",
        sub_id: 3,
        functions: &functions_in::<{ function_count(3) }>(3),
    },
    SubNamespaceDescriptor {
        name: "radiance",
        sub_id: 4,
        functions: &functions_in::<{ function_count(4) }>(4),
    },
    SubNamespaceDescriptor {
        name: "glyph",
        sub_id: 5,
        functions: &functions_in::<{ function_count(5) }>(5),
    },
    SubNamespaceDescriptor {
        name: "layout",
        sub_id: 6,
        functions: &functions_in::<{ function_count(6) }>(6),
    },
    SubNamespaceDescriptor {
        name: "kinetics",
        sub_id: 7,
        functions: &functions_in::<{ function_count(7) }>(7),
    },
    SubNamespaceDescriptor {
        name: "acoustics",
        sub_id: 8,
        functions: &functions_in::<{ function_count(8) }>(8),
    },
    SubNamespaceDescriptor {
        name: "electromagnetics",
        sub_id: 9,
        functions: &functions_in::<{ function_count(9) }>(9),
    },
    SubNamespaceDescriptor {
        name: "geodesy",
        sub_id: 10,
        functions: &functions_in::<{ function_count(10) }>(10),
    },
    SubNamespaceDescriptor {
        name: "discourse",
        sub_id: 11,
        functions: &functions_in::<{ function_count(11) }>(11),
    },
    SubNamespaceDescriptor {
        name: "chronicle",
        sub_id: 12,
        functions: &functions_in::<{ function_count(12) }>(12),
    },
    SubNamespaceDescriptor {
        name: "container",
        sub_id: 13,
        functions: &functions_in::<{ function_count(13) }>(13),
    },
    SubNamespaceDescriptor {
        name: "math",
        sub_id: 14,
        functions: &functions_in::<{ function_count(14) }>(14),
    },
    SubNamespaceDescriptor {
        name: "statistics",
        sub_id: 15,
        functions: &functions_in::<{ function_count(15) }>(15),
    },
    SubNamespaceDescriptor {
        name: "knowledge",
        sub_id: 16,
        functions: &functions_in::<{ function_count(16) }>(16),
    },
    SubNamespaceDescriptor {
        name: "geospatial",
        sub_id: 17,
        functions: &functions_in::<{ function_count(17) }>(17),
    },
    SubNamespaceDescriptor {
        name: "inference",
        sub_id: 18,
        functions: &functions_in::<{ function_count(18) }>(18),
    },
    SubNamespaceDescriptor {
        name: "epistemics",
        sub_id: 19,
        functions: &functions_in::<{ function_count(19) }>(19),
    },
    SubNamespaceDescriptor {
        name: "live",
        sub_id: 20,
        functions: &functions_in::<{ function_count(20) }>(20),
    },
    SubNamespaceDescriptor {
        name: "network",
        sub_id: 21,
        functions: &functions_in::<{ function_count(21) }>(21),
    },
    SubNamespaceDescriptor {
        name: "physics",
        sub_id: 22,
        functions: &functions_in::<{ function_count(22) }>(22),
    },
    SubNamespaceDescriptor {
        name: "topology",
        sub_id: 23,
        functions: &functions_in::<{ function_count(23) }>(23),
    },
    SubNamespaceDescriptor {
        name: "governance",
        sub_id: 24,
        functions: &functions_in::<{ function_count(24) }>(24),
    },
    SubNamespaceDescriptor {
        name: "cooperative",
        sub_id: 25,
        functions: &functions_in::<{ function_count(25) }>(25),
    },
    SubNamespaceDescriptor {
        name: "geometry",
        sub_id: 26,
        functions: &functions_in::<{ function_count(26) }>(26),
    },
    SubNamespaceDescriptor {
        name: "anatomy",
        sub_id: 27,
        functions: &functions_in::<{ function_count(27) }>(27),
    },
    SubNamespaceDescriptor {
        name: "twin",
        sub_id: 28,
        functions: &functions_in::<{ function_count(28) }>(28),
    },
    SubNamespaceDescriptor {
        name: "science",
        sub_id: 29,
        functions: &functions_in::<{ function_count(29) }>(29),
    },
    SubNamespaceDescriptor {
        name: "q42",
        sub_id: 30,
        functions: &functions_in::<{ function_count(30) }>(30),
    },
    SubNamespaceDescriptor {
        name: "solvers",
        sub_id: 31,
        functions: &functions_in::<{ function_count(31) }>(31),
    },
    SubNamespaceDescriptor {
        name: "economics",
        sub_id: 32,
        functions: &functions_in::<{ function_count(32) }>(32),
    },
    SubNamespaceDescriptor {
        name: "vision",
        sub_id: 33,
        functions: &functions_in::<{ function_count(33) }>(33),
    },
    SubNamespaceDescriptor {
        name: "wellfair",
        sub_id: 34,
        functions: &functions_in::<{ function_count(34) }>(34),
    },
    SubNamespaceDescriptor {
        name: "vibe",
        sub_id: 35,
        functions: &functions_in::<{ function_count(35) }>(35),
    },
    SubNamespaceDescriptor {
        name: "graph",
        sub_id: 36,
        functions: &functions_in::<{ function_count(36) }>(36),
    },
    SubNamespaceDescriptor {
        name: "sensing",
        sub_id: 37,
        functions: &functions_in::<{ function_count(37) }>(37),
    },
    SubNamespaceDescriptor {
        name: "vector",
        sub_id: 38,
        functions: &functions_in::<{ function_count(38) }>(38),
    },
    SubNamespaceDescriptor {
        name: "image",
        sub_id: 39,
        functions: &functions_in::<{ function_count(39) }>(39),
    },
    SubNamespaceDescriptor {
        name: "rights",
        sub_id: 40,
        functions: &functions_in::<{ function_count(40) }>(40),
    },
    SubNamespaceDescriptor {
        name: "cosmos",
        sub_id: 41,
        functions: &functions_in::<{ function_count(41) }>(41),
    },
    SubNamespaceDescriptor {
        name: "compute",
        sub_id: 42,
        functions: &functions_in::<{ function_count(42) }>(42),
    },
    SubNamespaceDescriptor {
        name: "linguistics",
        sub_id: 43,
        functions: &functions_in::<{ function_count(43) }>(43),
    },
    SubNamespaceDescriptor {
        name: "interchange",
        sub_id: 44,
        functions: &functions_in::<{ function_count(44) }>(44),
    },
    SubNamespaceDescriptor {
        name: "category",
        sub_id: 45,
        functions: &functions_in::<{ function_count(45) }>(45),
    },
    SubNamespaceDescriptor {
        name: "accessibility",
        sub_id: 46,
        functions: &functions_in::<{ function_count(46) }>(46),
    },
    SubNamespaceDescriptor {
        name: "quantum",
        sub_id: 47,
        functions: &functions_in::<{ function_count(47) }>(47),
    },
    SubNamespaceDescriptor {
        name: "narrative",
        sub_id: 48,
        functions: &functions_in::<{ function_count(48) }>(48),
    },
    SubNamespaceDescriptor {
        name: "logic",
        sub_id: 49,
        functions: &functions_in::<{ function_count(49) }>(49),
    },
    SubNamespaceDescriptor {
        name: "fabrication",
        sub_id: 50,
        functions: &functions_in::<{ function_count(50) }>(50),
    },
    SubNamespaceDescriptor {
        name: "privacy",
        sub_id: 51,
        functions: &functions_in::<{ function_count(51) }>(51),
    },
    SubNamespaceDescriptor {
        name: "infrastructure",
        sub_id: 52,
        functions: &functions_in::<{ function_count(52) }>(52),
    },
    SubNamespaceDescriptor {
        name: "control",
        sub_id: 53,
        functions: &functions_in::<{ function_count(53) }>(53),
    },
    SubNamespaceDescriptor {
        name: "environment",
        sub_id: 54,
        functions: &functions_in::<{ function_count(54) }>(54),
    },
    SubNamespaceDescriptor {
        name: "botany",
        sub_id: 55,
        functions: &functions_in::<{ function_count(55) }>(55),
    },
    SubNamespaceDescriptor {
        name: "anvil",
        sub_id: 56,
        functions: &functions_in::<{ function_count(56) }>(56),
    },
    SubNamespaceDescriptor {
        name: "storage",
        sub_id: 57,
        functions: &functions_in::<{ function_count(57) }>(57),
    },
    SubNamespaceDescriptor {
        name: "provenance",
        sub_id: 58,
        functions: &functions_in::<{ function_count(58) }>(58),
    },
    SubNamespaceDescriptor {
        name: "medical",
        sub_id: 59,
        functions: &functions_in::<{ function_count(59) }>(59),
    },
    SubNamespaceDescriptor {
        name: "matter",
        sub_id: 60,
        functions: &functions_in::<{ function_count(60) }>(60),
    },
    SubNamespaceDescriptor {
        name: "ai",
        sub_id: 61,
        functions: &functions_in::<{ function_count(61) }>(61),
    },
    SubNamespaceDescriptor {
        name: "crypto",
        sub_id: 62,
        functions: &functions_in::<{ function_count(62) }>(62),
    },
    SubNamespaceDescriptor {
        name: "chemistry",
        sub_id: 63,
        functions: &functions_in::<{ function_count(63) }>(63),
    },
    SubNamespaceDescriptor {
        name: "bio",
        sub_id: 64,
        functions: &functions_in::<{ function_count(64) }>(64),
    },
    SubNamespaceDescriptor {
        name: "biosphere",
        sub_id: 65,
        functions: &functions_in::<{ function_count(65) }>(65),
    },
    SubNamespaceDescriptor {
        name: "neuro",
        sub_id: 66,
        functions: &functions_in::<{ function_count(66) }>(66),
    },
    SubNamespaceDescriptor {
        name: "wellfare",
        sub_id: 67,
        functions: &functions_in::<{ function_count(67) }>(67),
    },
    SubNamespaceDescriptor {
        name: "poet",
        sub_id: 68,
        functions: &functions_in::<{ function_count(68) }>(68),
    },
    SubNamespaceDescriptor {
        name: "biology",
        sub_id: 69,
        functions: &functions_in::<{ function_count(69) }>(69),
    },
    SubNamespaceDescriptor {
        name: "openworld",
        sub_id: 70,
        functions: &functions_in::<{ function_count(70) }>(70),
    },
    SubNamespaceDescriptor {
        name: "zoology",
        sub_id: 71,
        functions: &functions_in::<{ function_count(71) }>(71),
    },
    SubNamespaceDescriptor {
        name: "microbiology",
        sub_id: 72,
        functions: &functions_in::<{ function_count(72) }>(72),
    },
    SubNamespaceDescriptor {
        name: "genomics",
        sub_id: 73,
        functions: &functions_in::<{ function_count(73) }>(73),
    },
    SubNamespaceDescriptor {
        name: "oceanography",
        sub_id: 74,
        functions: &functions_in::<{ function_count(74) }>(74),
    },
    SubNamespaceDescriptor {
        name: "meteorology",
        sub_id: 75,
        functions: &functions_in::<{ function_count(75) }>(75),
    },
    SubNamespaceDescriptor {
        name: "geology",
        sub_id: 76,
        functions: &functions_in::<{ function_count(76) }>(76),
    },
    SubNamespaceDescriptor {
        name: "agronomy",
        sub_id: 77,
        functions: &functions_in::<{ function_count(77) }>(77),
    },
    SubNamespaceDescriptor {
        name: "evolution",
        sub_id: 78,
        functions: &functions_in::<{ function_count(78) }>(78),
    },
    SubNamespaceDescriptor {
        name: "robotics",
        sub_id: 79,
        functions: &functions_in::<{ function_count(79) }>(79),
    },
    SubNamespaceDescriptor {
        name: "materials",
        sub_id: 80,
        functions: &functions_in::<{ function_count(80) }>(80),
    },
    SubNamespaceDescriptor {
        name: "ergonomics",
        sub_id: 81,
        functions: &functions_in::<{ function_count(81) }>(81),
    },
    SubNamespaceDescriptor {
        name: "urbanism",
        sub_id: 82,
        functions: &functions_in::<{ function_count(82) }>(82),
    },
    SubNamespaceDescriptor {
        name: "relativity",
        sub_id: 83,
        functions: &functions_in::<{ function_count(83) }>(83),
    },
    SubNamespaceDescriptor {
        name: "chemosensory",
        sub_id: 84,
        functions: &functions_in::<{ function_count(84) }>(84),
    },
];
