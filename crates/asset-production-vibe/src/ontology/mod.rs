//! Category-theoretic & ontological taxonomy, `vibescript-abi` provider descriptors,
//! 5-field parity-sealed `NQuin48` ontology triples, and `AgenticUtility` metadata.
//!
//! Every asset production operation is modeled as a pure, bounded morphism
//! `f: Domain -> Codomain` within a mathematical/physical category rather than a
//! legacy desktop-application "craft" namespace.

use serde_json::{json, Value};
use vibescript_abi::{
    EffectSet, FuncDescriptor, ParamQudtBoundsSpec, ParamSpec, PrimitiveKind, ResourceEnvelope,
};

/// Top-level mathematical/physical categories of the Hypermedia & QualiaDB asset ontology.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CategoryDescriptor {
    pub id: &'static str,
    pub sub_id: u16,
    pub iri: &'static str,
    pub object_space: &'static str,
    pubmorphism_purpose: &'static str,
    pub replaces_legacy_terms: &'static [&'static str],
}

pub const CATEGORIES: &[CategoryDescriptor] = &[
    CategoryDescriptor {
        id: "locus",
        sub_id: 1,
        iri: "https://qualiadb.org/ontology/hypermedia/category#Locus",
        object_space: "Locus1D, Locus2D, PathComplex, ConstraintSystem",
        pubmorphism_purpose: "1D/2D parametric and planar geometric loci, Bézier splines, path booleans, offsets, sketch constraint solving, and SVG/DXF projection",
        replaces_legacy_terms: &["vectorcraft", "profile", "drafting"],
    },
    CategoryDescriptor {
        id: "manifold",
        sub_id: 2,
        iri: "https://qualiadb.org/ontology/hypermedia/category#Manifold",
        object_space: "SurfaceManifold3D, SolidManifold3D, Manifold10D",
        pubmorphism_purpose: "3D/10D spatial & solid manifolds, extrusion, revolution, lofting, CSG mesh booleans, UV atlas parameterization, and .10d container sealing",
        replaces_legacy_terms: &["cadcraft", "mesh"],
    },
    CategoryDescriptor {
        id: "surface",
        sub_id: 3,
        iri: "https://qualiadb.org/ontology/hypermedia/category#Surface",
        object_space: "TangentFrameField, MaterialSheaf, ProceduralField",
        pubmorphism_purpose: "Intrinsic surface tangent frames, procedural material node graphs, PBR albedo/normal/ORM map synthesis, and 3D mesh map baking",
        replaces_legacy_terms: &["materialcraft", "texturecraft"],
    },
    CategoryDescriptor {
        id: "radiance",
        sub_id: 4,
        iri: "https://qualiadb.org/ontology/hypermedia/category#Radiance",
        object_space: "RadianceLattice2D, LayerStack, MaskLattice, ColorSpace",
        pubmorphism_purpose: "2D spectral, linear-light, and straight-alpha RGBA lattices, layer composition, morphological masks, 3D LUTs, RAW development, and PNG/PSD codecs",
        replaces_legacy_terms: &["photocraft", "lightcraft", "image", "rgba"],
    },
    CategoryDescriptor {
        id: "glyph",
        sub_id: 5,
        iri: "https://qualiadb.org/ontology/hypermedia/category#Glyph",
        object_space: "TypefaceManifold, ShapedGlyphRun, TextMetrics",
        pubmorphism_purpose: "OpenType font table parsing, HarfBuzz/HarfRust glyph shaping, outline extraction, kerning/metrics, and glyph run rendering",
        replaces_legacy_terms: &["font-kit", "typography"],
    },
    CategoryDescriptor {
        id: "layout",
        sub_id: 6,
        iri: "https://qualiadb.org/ontology/hypermedia/category#Layout",
        object_space: "BoxTree, ConstraintLayout, ScopedThemeTokens",
        pubmorphism_purpose: "Flex and grid spatial box-tree layout solving, responsive viewport constraints, and Webizen scoped theme/state sheet synthesis",
        replaces_legacy_terms: &["figcraft", "ui-layout"],
    },
    CategoryDescriptor {
        id: "kinetics",
        sub_id: 7,
        iri: "https://qualiadb.org/ontology/hypermedia/category#Kinetics",
        object_space: "TimebaseRational, TrajectoryCurve,KinematicChain, SceneGraph",
        pubmorphism_purpose: "Rational frame-time lattices, keyframe/spring trajectories, skeletal rigs, two-bone IK, XPBD islands, DirectSpace queries, funnel+ORCA navigation, NLA channelbags, and Lottie/pose compilation",
        replaces_legacy_terms: &["effectcraft", "timeline", "animation"],
    },
    CategoryDescriptor {
        id: "acoustics",
        sub_id: 8,
        iri: "https://qualiadb.org/ontology/hypermedia/category#Acoustics",
        object_space: "PressureWave1D, SpectralFrame, MixBusGraph",
        pubmorphism_purpose: "Acoustic wave synthesis, biquad/compressor/reverb DSP, multi-track bus mixing, and PCM WAV/AAC/Opus codecs",
        replaces_legacy_terms: &["soundcraft", "audio"],
    },
    CategoryDescriptor {
        id: "electromagnetics",
        sub_id: 9,
        iri: "https://qualiadb.org/ontology/hypermedia/category#Electromagnetics",
        object_space: "EmfVolume5D, StokesPolarization, SpectralDistribution",
        pubmorphism_purpose: "4D/5D wave-optical and electromagnetic field lattices, Poynting flux, Stokes polarization, Q42EMF64 (.emf) sealing, and spectral slice previews",
        replaces_legacy_terms: &["emf-sim", "optical-field"],
    },
    CategoryDescriptor {
        id: "geodesy",
        sub_id: 10,
        iri: "https://qualiadb.org/ontology/hypermedia/category#Geodesy",
        object_space: "HeightfieldTile, GeodesicPatch, MatterBrickM64",
        pubmorphism_purpose: "Planetary/terrain elevation lattices, reversible sculpt/stamp/smooth brush morphisms, .m64 matter brick compilation, and GIS bake (WGS84 / OSM vector transcode; DEM/STAC ingest later)",
        replaces_legacy_terms: &["terrain-craft", "world-sculpt"],
    },
    CategoryDescriptor {
        id: "discourse",
        sub_id: 11,
        iri: "https://qualiadb.org/ontology/hypermedia/category#Discourse",
        object_space: "FoliatedDocument, ProseTree, SlideDeck, RelationalGrid, ReviewGallery",
        pubmorphism_purpose: "Structured rhetorical, tabular, and archival projections: PDF foliation, DOCX prose, PPTX slide decks, XLSX/SVG charts, and self-contained HTML review galleries",
        replaces_legacy_terms: &["wordcraft", "deckcraft", "gridcraft", "poet-pdf", "preview"],
    },
    CategoryDescriptor {
        id: "chronicle",
        sub_id: 12,
        iri: "https://qualiadb.org/ontology/hypermedia/category#Chronicle",
        object_space: "TemporalPacketStream, IsobmffContainer",
        pubmorphism_purpose: "Synchronized audio-visual packet streams, H.264/VP9/AV1 video encoding, and ISOBMFF (.mp4) container muxing",
        replaces_legacy_terms: &["filmcraft", "video-mux"],
    },
    CategoryDescriptor {
        id: "container",
        sub_id: 13,
        iri: "https://qualiadb.org/ontology/hmc#Package",
        object_space: "HmcBundle, SemanticModel, PackageDelta",
        pubmorphism_purpose: "Pack resource ranges, semantic models and version deltas.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "math",
        sub_id: 14,
        iri: "https://qualiadb.org/ontology/math#SymbolicAlgebra",
        object_space: "CasExpression, Equation, NQuinAst",
        pubmorphism_purpose: "Solve bounded symbolic problems and cite expression trees in Q42.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "statistics",
        sub_id: 15,
        iri: "https://qualiadb.org/ontology/production#StatisticalInference",
        object_space: "NumericTable, ProbabilitySimplex, EconomicModel",
        pubmorphism_purpose: "Evaluate statistical and economic models over tabular or graph data.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "knowledge",
        sub_id: 16,
        iri: "https://qualiadb.org/ontology/production#Modality",
        object_space: "NamedQ42Graph, ModalityVerdict",
        pubmorphism_purpose: "Evaluate evidence, argumentation and agency constraints against a selected graph.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "geospatial",
        sub_id: 17,
        iri: "https://qualiadb.org/ontology/production#GeospatialModel",
        object_space: "M64GeoRaster, Corridor, Isogloss, Toponym",
        pubmorphism_purpose: "Author terrain corridors and geographic semantic assets.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "inference",
        sub_id: 18,
        iri: "https://qualiadb.org/ontology/production#InferenceAuthoring",
        object_space: "Q42Journal, ConditioningProfile",
        pubmorphism_purpose: "Stage and verify graph transactions and conditioning plans.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "epistemics",
        sub_id: 19,
        iri: "https://qualiadb.org/ontology/production#EpistemicAudit",
        object_space: "ResearchEvidence, NamedQ42Graph, AuditReport",
        pubmorphism_purpose: "Ground research and forensic analysis in admitted evidence.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "live",
        sub_id: 20,
        iri: "https://qualiadb.org/ontology/production#LiveAuthoring",
        object_space: "CueStack, CompanionApp, PortalWorld, XrBinding",
        pubmorphism_purpose: "Author retained live-stage and world manifests.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "network",
        sub_id: 21,
        iri: "https://qualiadb.org/ontology/production#NetworkArtifact",
        object_space: "SolidTurtle, QdnfFrame, CorpusBundle",
        pubmorphism_purpose: "Prepare offline exchange artifacts and corpus receipts.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "physics",
        sub_id: 22,
        iri: "https://qualiadb.org/ontology/production#ContinuumPhysics",
        object_space: "MultiphaseMixture, CartoonKinematicState",
        pubmorphism_purpose: "Evaluate multiphase material properties and stylized deformation.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "topology",
        sub_id: 23,
        iri: "https://qualiadb.org/ontology/production#HarbouredTopology",
        object_space: "GeometryComplex, AnchoredCsrGraph",
        pubmorphism_purpose: "Induce and query multiple anchored graphs within a geometry complex.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "governance",
        sub_id: 24,
        iri: "https://qualiadb.org/ontology/production#SemanticInstrument",
        object_space: "Instrument, Policy, ConsentSnapshot",
        pubmorphism_purpose: "Evaluate admitted policies, instruments and consent evidence.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "cooperative",
        sub_id: 25,
        iri: "https://qualiadb.org/ontology/production#ContributionLifecycle",
        object_space: "Contribution, LedgerEntry, Delegation",
        pubmorphism_purpose: "Evaluate staged contributions and accountable delegation.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "geometry",
        sub_id: 26,
        iri: "https://qualiadb.org/ontology/production#ComputationalGeometry",
        object_space: "PlanarProfile, SurfaceMesh, TetMesh, SolidArrangement",
        pubmorphism_purpose: "Refine meshes, construct arrangements and certify finite element boundaries.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "anatomy",
        sub_id: 27,
        iri: "https://qualiadb.org/ontology/production#AnatomicalAsset",
        object_space: "CardiacContainer, MatterVolume, EvidenceManifest",
        pubmorphism_purpose: "Seal retained anatomical assets and index observed work graph evidence.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "twin",
        sub_id: 28,
        iri: "https://qualiadb.org/ontology/production#EntityAffordance",
        object_space: "EntityOntology, Ethogram, ObserverProjection",
        pubmorphism_purpose: "Evaluate authored behavior and project an observer-relative entity view.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "science",
        sub_id: 29,
        iri: "https://qualiadb.org/ontology/production#ScientificValidation",
        object_space: "OracleParameters, Measurement, ValidationReceipt",
        pubmorphism_purpose: "Evaluate physical and numerical invariants.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "q42",
        sub_id: 30,
        iri: "https://qualiadb.org/ontology/production#SpatialSemanticResources",
        object_space: "SpatialPredicate, SituatedPlaceTime, ModelSubstrate",
        pubmorphism_purpose: "Encode situated facts and verify addressed resources.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "solvers",
        sub_id: 31,
        iri: "https://qualiadb.org/ontology/production#NumericalSolvers",
        object_space: "Graph, Matrix, NumericCube, TensorCommitment",
        pubmorphism_purpose: "Evaluate bounded numerical and integrity operators.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "economics",
        sub_id: 32,
        iri: "https://qualiadb.org/ontology/production#ComputationalEconomics",
        object_space: "PreferenceMatrix, MarketScenario, EngineeringLoadHistory",
        pubmorphism_purpose: "Evaluate bounded market and engineering scenarios.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "vision",
        sub_id: 33,
        iri: "https://qualiadb.org/ontology/production#VisionObservations",
        object_space: "Image, VoxelVolume, ObservedSpectrum, OpticalDensity",
        pubmorphism_purpose: "Evaluate bounded image and optical observations.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "wellfair",
        sub_id: 34,
        iri: "https://qualiadb.org/ontology/production#WellFairSafeguards",
        object_space: "CohortScope, ConsentGrant, BranchingTimeModel",
        pubmorphism_purpose: "Evaluate authored access and temporal policy scenarios.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "vibe",
        sub_id: 35,
        iri: "https://qualiadb.org/ontology/production#VibeTooling",
        object_space: "SourceProgram, Bytecode, Texture, OrbitalFunction",
        pubmorphism_purpose: "Inspect retained source programs, rendering resources and orbital functions.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "graph",
        sub_id: 36,
        iri: "https://qualiadb.org/ontology/production#TemporalAndQuotedGraphs",
        object_space: "RetainedRdf, Q42Volume, TemporalCommits, RdfStarStatement",
        pubmorphism_purpose: "Verify graph equivalence, transform graph history and annotate statements.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "sensing",
        sub_id: 37,
        iri: "https://qualiadb.org/ontology/production#SensingGeometry",
        object_space: "RadioLink, ObstructionSample, ClearanceObservation",
        pubmorphism_purpose: "Evaluate physical sensing geometry and derive explicit observations.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "vector",
        sub_id: 38,
        iri: "https://qualiadb.org/ontology/production#VectorProfiles",
        object_space: "BezierContour, PlanarProfile, WindingMoments",
        pubmorphism_purpose: "Evaluate and transform authored vector contours.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "image",
        sub_id: 39,
        iri: "https://qualiadb.org/ontology/production#RadianceSegmentation",
        object_space: "RadianceLattice, SuperpixelLabel, RefinedMask",
        pubmorphism_purpose: "Derive explicit image regions and masks.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "rights",
        sub_id: 40,
        iri: "https://qualiadb.org/ontology/production#RightsAndUsageEvidence",
        object_space: "UsageAccession, WorkAttribution, CollectivePool",
        pubmorphism_purpose: "Evaluate admitted usage rights and associated accounting evidence.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "cosmos",
        sub_id: 41,
        iri: "https://qualiadb.org/ontology/production#OrbitalEphemerides",
        object_space: "OrbitSource, ReferenceFrame, Trajectory",
        pubmorphism_purpose: "Evaluate celestial trajectories in a declared coordinate frame.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "compute",
        sub_id: 42,
        iri: "https://qualiadb.org/ontology/production#CalibratedComputeCartridges",
        object_space: "TrainingDataset, ComputeCartridge, CalibrationReceipt",
        pubmorphism_purpose: "Seal and evaluate calibrated native compute cartridges.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "linguistics",
        sub_id: 43,
        iri: "https://qualiadb.org/ontology/production#SpatiotemporalSemiotics",
        object_space: "HistoricalObservation, ArchiveIdentity, SemanticDriftGraph",
        pubmorphism_purpose: "Resolve historical observations in their authored spatial and temporal contexts.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "interchange",
        sub_id: 44,
        iri: "https://qualiadb.org/ontology/production#ScientificStudioInterchange",
        object_space: "ScientificAsset, PhysicalUnitDeclaration, InterchangeReceipt",
        pubmorphism_purpose: "Preserve canonical physical declarations across scientific and studio assets.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "category",
        sub_id: 45,
        iri: "https://qualiadb.org/ontology/production#CompositionalFormalStructures",
        object_space: "AttributedGraph, StructurePreservingMap, UniversalConstructionWitness",
        pubmorphism_purpose: "Derive finite composed structures and retain the corresponding map witnesses.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "accessibility",
        sub_id: 46,
        iri: "https://qualiadb.org/ontology/production#AccessibleMediaAndTactileAssets",
        object_space: "AccessibleText, AuthoredBraille, TactileManifold",
        pubmorphism_purpose: "Preserve accessible authoring semantics in admitted tangible and digital outputs.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "quantum",
        sub_id: 47,
        iri: "https://qualiadb.org/ontology/production#UnitaryCircuitSimulation",
        object_space: "BoundedCircuit, ComplexStateVector, BasisMeasurement",
        pubmorphism_purpose: "Simulate admitted offline circuits and retain basis measurement evidence.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "narrative",
        sub_id: 48,
        iri: "https://qualiadb.org/ontology/production#LinearTokenWorldGrammar",
        object_space: "NarrativeAtom, LinearRule, WorldStateWitness",
        pubmorphism_purpose: "Apply authored token rules and validate finite narrative reachability traces.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "logic",
        sub_id: 49,
        iri: "https://qualiadb.org/ontology/production#BoundedFormalLogic",
        object_space: "CnfProblem, ProofTerm, FormalEvidence",
        pubmorphism_purpose: "Check bounded formal problems and expose the admitted evidence and resource limits.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "fabrication",
        sub_id: 50,
        iri: "https://qualiadb.org/ontology/production#CivilianFabrication",
        object_space: "ManufacturingMesh, SheetProfile, ModelPackage",
        pubmorphism_purpose: "Evaluate and prepare admitted civilian manufacturing geometry.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "privacy",
        sub_id: 51,
        iri: "https://qualiadb.org/ontology/production#ScopedRasterPrivacy",
        object_space: "RasterRedactionRegion, RedactedImage, PrivacyEvidence",
        pubmorphism_purpose: "Apply declared privacy operations to admitted raster data and report their coverage.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "infrastructure",
        sub_id: 52,
        iri: "https://qualiadb.org/ontology/production#CivilInfrastructure",
        object_space: "Microgrid, VehicleTrajectory, HydraulicNetwork",
        pubmorphism_purpose: "Evaluate admitted offline civil infrastructure models.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "control",
        sub_id: 53,
        iri: "https://qualiadb.org/ontology/production#OfflineControlScan",
        object_space: "BooleanInstruction, RegisterTrace, ScanCycle",
        pubmorphism_purpose: "Evaluate bounded authored control scans and expose their traces.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "environment",
        sub_id: 54,
        iri: "https://qualiadb.org/ontology/production#EnvironmentalSimulation",
        object_space: "WaterColumn, Ecotope, CoverField",
        pubmorphism_purpose: "Evaluate bounded civilian environmental inputs and report model scope.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "botany",
        sub_id: 55,
        iri: "https://qualiadb.org/ext/qualia/botany#",
        object_space: "Plant topology and environmental inputs",
        pubmorphism_purpose: "Model plant phenology and geometry.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "anvil",
        sub_id: 56,
        iri: "https://qualiadb.org/ext/qualia/anvil#",
        object_space: "Declared compute capability and routing models",
        pubmorphism_purpose: "Plan offline compute placement within capability constraints.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "storage",
        sub_id: 57,
        iri: "https://qualiadb.org/ext/qualia/storage#",
        object_space: "Storage zone models and placement plans",
        pubmorphism_purpose: "Plan bounded logical storage placement.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "provenance",
        sub_id: 58,
        iri: "https://qualiadb.org/ext/qualia/provenance#",
        object_space: "Creation lineage anchors and evidence",
        pubmorphism_purpose: "Seal and verify detached creation provenance.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "medical",
        sub_id: 59,
        iri: "https://qualiadb.org/ext/qualia/medical#",
        object_space: "Synthetic medical imaging fixtures",
        pubmorphism_purpose: "Reconstruct explicitly synthetic projection data.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "matter",
        sub_id: 60,
        iri: "https://qualiadb.org/ext/qualia/matter#",
        object_space: "Material stratum and thermal state",
        pubmorphism_purpose: "Evaluate bounded material response.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "ai",
        sub_id: 61,
        iri: "https://qualiadb.org/ext/qualia/ai#",
        object_space: "Local model interpretation diagnostics",
        pubmorphism_purpose: "Inspect aggregate local model behavior.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "crypto",
        sub_id: 62,
        iri: "https://qualiadb.org/ext/qualia/crypto#",
        object_space: "Offline cryptographic evidence and verification",
        pubmorphism_purpose: "Verify bounded retained cryptographic evidence.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "chemistry",
        sub_id: 63,
        iri: "https://qualiadb.org/ext/qualia/chemistry#",
        object_space: "Bounded numerical kinetics and incidence systems",
        pubmorphism_purpose: "Evaluate declared bounded kinetic and flux models.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "bio",
        sub_id: 64,
        iri: "https://qualiadb.org/ext/qualia/bio#",
        object_space: "Bounded teaching models for compartment transport",
        pubmorphism_purpose: "Evaluate normalized transport fixtures.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "biosphere",
        sub_id: 65,
        iri: "https://qualiadb.org/ext/qualia/biosphere#",
        object_space: "Bounded ecological exchange models and provenance",
        pubmorphism_purpose: "Evaluate authored compartment exchange.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "neuro",
        sub_id: 66,
        iri: "https://qualiadb.org/ext/qualia/neuro#",
        object_space: "Published offline numerical membrane benchmarks",
        pubmorphism_purpose: "Evaluate fixed illustrative membrane trajectories.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "wellfare",
        sub_id: 67,
        iri: "https://qualiadb.org/ext/qualia/wellfare#",
        object_space: "Fixed educational wellbeing model fixtures",
        pubmorphism_purpose: "Inspect native system-weight behavior on fictional fixtures.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "poet",
        sub_id: 68,
        iri: "https://qualiadb.org/ext/qualia/poet#",
        object_space: "Signed event grants and offline action bindings",
        pubmorphism_purpose: "Verify detached event grants against admitted action and Aura evidence.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "biology",
        sub_id: 69,
        iri: "https://qualiadb.org/ext/qualia/biology#",
        object_space: "Authored static inert geometry and probe-shell measurements",
        pubmorphism_purpose: "Measure exposed area in an explicitly inert geometric chain.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "openworld",
        sub_id: 70,
        iri: "https://qualiadb.org/ext/qualia/openworld#",
        object_space: "WorldCell10D, WorldPartitionManifest, DynamicTimeOfDay, StreamingProxy",
        pubmorphism_purpose: "World-partition cell streaming, seamless horizon HLOD impostors, volumetric weather, and persistent multi-user spatial worlds.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "zoology",
        sub_id: 71,
        iri: "https://qualiadb.org/ext/qualia/zoology#",
        object_space: "FaunaMorphology10D, GaitLocomotionRig, EthologicalFlock",
        pubmorphism_purpose: "Comparative vertebrate/invertebrate morphology, allometric locomotion gaits, plumage/pelage kinematics, and ethology.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "microbiology",
        sub_id: 72,
        iri: "https://qualiadb.org/ext/qualia/microbiology#",
        object_space: "BiofilmLatticeM64, MicrobialConsortium, ViralCapsid10D",
        pubmorphism_purpose: "Microbial growth kinetics, quorum-sensing biofilms, rhizosphere consortia, and viral capsid/phage topology.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "genomics",
        sub_id: 73,
        iri: "https://qualiadb.org/ext/qualia/genomics#",
        object_space: "PangenomeGraphQ42, EpigeneticProfile, BioculturalArchiveHmc",
        pubmorphism_purpose: "Sanctuary-resident pangenomics, epigenetics (5mC/ATAC-seq), CRISPR off-target auditing, and Local Contexts BC biocultural custody.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "oceanography",
        sub_id: 74,
        iri: "https://qualiadb.org/ext/qualia/oceanography#",
        object_space: "BathymetryM64, SpectralWaveField, ThermohalineColumn",
        pubmorphism_purpose: "Spectral ocean swells, coastal breaking surf, tidal/thermohaline circulation, and benthic acoustic propagation.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "meteorology",
        sub_id: 75,
        iri: "https://qualiadb.org/ext/qualia/meteorology#",
        object_space: "AtmosphericColumnM64, ConvectiveCell, SynopticFront",
        pubmorphism_purpose: "Mesoscale boundary-layer flow, cloud microphysics, precipitation/lightning thermodynamics, and urban microclimate.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "geology",
        sub_id: 76,
        iri: "https://qualiadb.org/ext/qualia/geology#",
        object_space: "StratigraphicVolumeM64, FaultSystem, MineralPhaseDiagram",
        pubmorphism_purpose: "Tectonic stratigraphy, karst/fluvial geomorphology, volcanic/seismic hazard fields, and petrophysical logs.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "agronomy",
        sub_id: 77,
        iri: "https://qualiadb.org/ext/qualia/agronomy#",
        object_space: "SoilWaterColumnM64, CropCanopyTwin, RegenerativeRotationQ42",
        pubmorphism_purpose: "Regenerative polyculture, soil carbon/nitrogen cycling, precision irrigation, and agroforestry yield twins.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "evolution",
        sub_id: 78,
        iri: "https://qualiadb.org/ext/qualia/evolution#",
        object_space: "PhylogeneticTreeQ42, FitnessLandscape, CoevolutionState",
        pubmorphism_purpose: "Phylogenetic tree reconstruction, population-genetics allele dynamics, and ecological co-evolution modeling.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "robotics",
        sub_id: 79,
        iri: "https://qualiadb.org/ext/qualia/robotics#",
        object_space: "KinematicChainUrdf, MotionPlanTrajectory, GraspWrenchCone",
        pubmorphism_purpose: "Whole-body inverse dynamics, collision-free motion planning, force-closure grasping, and sim-to-real calibration.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "materials",
        sub_id: 80,
        iri: "https://qualiadb.org/ext/qualia/materials#",
        object_space: "MicrostructureM64, PhaseFieldAlloy, NdtCertificationReceipt",
        pubmorphism_purpose: "Anisotropic crystal plasticity, solidification porosity/HAZ certification, composite lamination, and fatigue lifing.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "ergonomics",
        sub_id: 81,
        iri: "https://qualiadb.org/ext/qualia/ergonomics#",
        object_space: "AnthropometricEnvelope10D, PostureLoadScore, ReachWorkspace",
        pubmorphism_purpose: "Human-factors reach envelopes, RULA/REBA musculoskeletal load audits, and inclusive universal-design verification.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "urbanism",
        sub_id: 82,
        iri: "https://qualiadb.org/ext/qualia/urbanism#",
        object_space: "DistrictParcelGraphQ42, ParkCanopyMicroclimate, TransitIsochrone",
        pubmorphism_purpose: "Civic parks, biophilic urban corridors, daylight/wind-comfort envelopes, and 15-minute multimodal accessibility.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "relativity",
        sub_id: 83,
        iri: "https://qualiadb.org/ext/qualia/relativity#",
        object_space: "MinkowskiCausalVaultQ42, ObserverWorldline10D, RelativisticEmf",
        pubmorphism_purpose: "Lorentz-invariant Minkowski light-cone NQuin causality, accelerated worldline aberration, Terrell-Penrose rotation, and Doppler beaming.",
        replaces_legacy_terms: &[],
    },
    CategoryDescriptor {
        id: "chemosensory",
        sub_id: 84,
        iri: "https://qualiadb.org/ext/qualia/chemosensory#",
        object_space: "MassSpectrumCube, TurbulentVocPlume3D, GpcrReceptorProfileQ42",
        pubmorphism_purpose: "GC-MS/LC-MS fragmentation deconvolution, turbulent filament VOC odor/hazard plumes, and olfactory/gustatory GPCR affinity profiles.",
        replaces_legacy_terms: &[],
    },
];

/// Agentic utility and ontological grounding for a single asset production morphism.
#[derive(Debug, Clone, Copy)]
pub struct AgenticMorphismSpec {
    /// Canonical categorical identifier (`hypermedia.<category>.<morphism>`).
    pub id: &'static str,
    /// Historical `hypermedia.*` or `synth.*` compatibility aliases that resolve to `id`.
    pub aliases: &'static [&'static str],
    /// Category identifier (`locus`, `manifold`, `surface`, `radiance`, etc.).
    pub category: &'static str,
    /// Morphism short name within the category.
    pub morphism: &'static str,
    /// Underlying owner crate/module in `hypermedia-production`, `qualia-core-db`, or `etalon`.
    pub owner: &'static str,
    /// Concise human & agent summary.
    pub summary: &'static str,
    /// Formal domain object signature.
    pub domain: &'static str,
    /// Formal codomain object signature.
    pub codomain: &'static str,
    /// Category-theoretic morphism classification (`Constructor`, `Endomorphism`, `Functor`, `NaturalTransformation`, `CoalgebricProjection`, `AlgebraicFold`).
    pub morphism_kind: &'static str,
    /// Teleological grounding: why an agent invokes this morphism and what real-world/UI problem it solves.
    pub teleology: &'static str,
    /// Physical units, coordinate conventions, and color/numerical invariants.
    pub units_and_frames: &'static str,
    /// Argument schema specification.
    pub arguments: &'static str,
    /// Upstream/downstream canonical morphism IDs that naturally compose with this morphism.
    pub composable_with: &'static [&'static str],
    /// How human reviewers and agents visually/auditorily inspect the codomain.
    pub human_preview_affordance: &'static str,
    /// VibeScript ABI function descriptor with 5-field parity `NQuin48` spans.
    pub abi_descriptor: FuncDescriptor,
}

pub(super) const DEFAULT_PARAMS: &[ParamSpec] = &[ParamSpec::slice("args_record", PrimitiveKind::U8, 0, u32::MAX)];
pub(super) const DEFAULT_ENVELOPE: ResourceEnvelope = ResourceEnvelope {
    max_ticks: 50_000_000,
    max_scratch_bytes: 64 * 1024 * 1024,
    max_vram_bytes: 0,
    max_output_bytes: 16 * 1024 * 1024,
    max_spawned_tasks: 0,
    flags: 0,
};

macro_rules! morphism_func {
    ($name:expr, $iri:expr, $sub_id:expr, $func_id:expr, $sig:expr, $span_idx:expr $(,)?) => {
        morphism_func!(
            $name,
            $iri,
            $sub_id,
            $func_id,
            $sig,
            $span_idx,
            DEFAULT_PARAMS,
            EffectSet::PURE_COMPUTE,
            DeterminismGuarantee::DeterministicExact,
            ReversibilityKind::PureNoState,
        )
    };
    (
        $name:expr, $iri:expr, $sub_id:expr, $func_id:expr, $sig:expr, $span_idx:expr,
        $params:expr, $effects:expr, $determinism:expr, $reversibility:expr $(,)?
    ) => {
        FuncDescriptor::const_new(
            $name,
            $iri,
            StableFuncId::new($sub_id, $func_id),
            $sig,
            $params,
            PrimitiveKind::U64,
            1,
            $effects,
            $determinism,
            $reversibility,
            DEFAULT_ENVELOPE,
            (($span_idx as u32) * 3, 1),
            (($span_idx as u32) * 3 + 1, 1),
            (($span_idx as u32) * 3 + 2, 1),
        )
    };
}


mod base_locus_manifold_radiance_acoustics;
mod base_vector_rgba_surface_glyph;
mod base_layout_color_photo_csg;
mod base_pbr_emf_geodesy_kinetics_chronicle;
mod base_discourse_generative_locus_topology;
mod base_sdf_botany_uv_gi_bidi;
mod base_diegetic_xpbd_bus_vox0_continuum;
mod base_anatomy_sketch_bim_materialx;
mod base_hdr_foliation_fem_garment_clinical;
mod expansion_holographic_skl2_and_qualia_bridges;
mod expansion_cutaway_vehicle_dca_surfels;
mod expansion_studio_media_navmesh_vbd_rights;
mod expansion_multiphase_gtop_p64_ethogram;
mod expansion_instruments_coop_cardiac_qdnf;
mod expansion_passivity_ddg_bioacoustics_cof;
mod expansion_broadcast_csi_hydrology_office_roto;
mod expansion_category_kan;
mod expansion_scientific_qudt;
mod expansion_tactile_braille;
mod expansion_laban_choreography;
mod expansion_p64_and_datacube;
mod expansion_semantic_metrology_and_working_set;
mod expansion_continuum_acoustics_and_codecs;
mod expansion_anatomy_botany_and_cosmos;
mod expansion_cad_fabrication_and_infrastructure;
mod expansion_optics_geoscience_and_provenance;
mod expansion_clinical_biosphere_and_neuro;
mod expansion_stego_immunology_and_sar;
mod expansion_emf_impostor_and_multibackend;
mod expansion_cad_tsdf_enclosure;
mod expansion_surface_procedural_and_bake;
mod expansion_parametric_cad_and_multibody;
mod expansion_vector_drafting_and_print;
mod expansion_biosphere_forge_and_provenance;
mod expansion_domain_codecs_and_studio;
mod expansion_tier2_containers_and_abi;
mod expansion_tier2_crypto_governance_and_studio;
mod expansion_tier3_structural_inverses;
mod expansion_tier4_formal_and_interchange;
mod expansion_tier3_adjoint_inverses;
mod expansion_tier4_multiphysics_clinical_civic;
mod expansion_tier5_vfx_3dgs_rigging_xr;
mod expansion_tier5_extreme_physics_and_phonology;
mod expansion_plenum_pillar19_relativity_astro_eclss;
mod expansion_plenum_pillar20_emf_haptics_chemosensory;
mod expansion_plenum_pillar21_materials_fab_energy;
mod expansion_plenum_pillar22_biomed_omics_sanctuary;
mod expansion_plenum_pillar23_fiduciary_law_heritage;
mod expansion_plenum_pillar24_mindware_silicon_millennial;
mod expansion_vol3_pillar13a_openworld_geodesy_geospatial;
mod expansion_vol3_pillar13b_cosmos_earth_urban;
mod expansion_vol3_pillar14_life_sciences;
mod expansion_vol3_pillar15_physics_quantum_robotics;
mod expansion_vol3_pillar16_math_logic_fab;
mod expansion_vol3_pillar17_knowledge_ai_vibe;
mod expansion_vol3_pillar18_governance_privacy_storage;
mod expansion_vol2_wave12_imaging_3d_surface;
mod expansion_vol2_wave13_rig_game_vfx_nle;
mod expansion_vol2_wave14_audio_dtp_cad_hypermedia;
mod nquins;
mod qudt_bounds_vol2_vol3;
mod vibe_descriptors;

#[cfg(test)]
mod tests;

pub use nquins::ONTOLOGY_NQUINS;
pub use vibe_descriptors::{HypermediaOntologyProvider, HYPERMEDIA_PROVIDER_DESCRIPTOR};

#[allow(long_running_const_eval)]
pub(crate) const EXPANSION: &[AgenticMorphismSpec] = &concat_morphisms::<{
    expansion_holographic_skl2_and_qualia_bridges::BATCH.len()
        + expansion_multiphase_gtop_p64_ethogram::BATCH.len()
        + expansion_instruments_coop_cardiac_qdnf::BATCH.len()
        + expansion_passivity_ddg_bioacoustics_cof::BATCH.len()
        + expansion_cutaway_vehicle_dca_surfels::BATCH.len()
        + expansion_broadcast_csi_hydrology_office_roto::BATCH.len()
        + expansion_studio_media_navmesh_vbd_rights::BATCH.len()
        + expansion_scientific_qudt::BATCH.len()
        + expansion_laban_choreography::BATCH.len()
        + expansion_p64_and_datacube::BATCH.len()
        + expansion_category_kan::BATCH.len()
        + expansion_tactile_braille::BATCH.len()
        + expansion_continuum_acoustics_and_codecs::BATCH.len()
        + expansion_anatomy_botany_and_cosmos::BATCH.len()
        + expansion_cad_fabrication_and_infrastructure::BATCH.len()
        + expansion_optics_geoscience_and_provenance::BATCH.len()
        + expansion_clinical_biosphere_and_neuro::BATCH.len()
        + expansion_stego_immunology_and_sar::BATCH.len()
        + expansion_semantic_metrology_and_working_set::BATCH.len()
        + expansion_emf_impostor_and_multibackend::BATCH.len()
        + expansion_cad_tsdf_enclosure::BATCH.len()
        + expansion_surface_procedural_and_bake::BATCH.len()
        + expansion_parametric_cad_and_multibody::BATCH.len()
        + expansion_vector_drafting_and_print::BATCH.len()
        + expansion_biosphere_forge_and_provenance::BATCH.len()
        + expansion_domain_codecs_and_studio::BATCH.len()
        + expansion_tier2_containers_and_abi::BATCH.len()
        + expansion_tier2_crypto_governance_and_studio::BATCH.len()
        + expansion_tier3_structural_inverses::BATCH.len()
        + expansion_tier4_formal_and_interchange::BATCH.len()
        + expansion_tier3_adjoint_inverses::BATCH.len()
        + expansion_tier4_multiphysics_clinical_civic::BATCH.len()
        + expansion_tier5_vfx_3dgs_rigging_xr::BATCH.len()
        + expansion_tier5_extreme_physics_and_phonology::BATCH.len()
        + expansion_plenum_pillar19_relativity_astro_eclss::BATCH.len()
        + expansion_plenum_pillar20_emf_haptics_chemosensory::BATCH.len()
        + expansion_plenum_pillar21_materials_fab_energy::BATCH.len()
        + expansion_plenum_pillar22_biomed_omics_sanctuary::BATCH.len()
        + expansion_plenum_pillar23_fiduciary_law_heritage::BATCH.len()
        + expansion_plenum_pillar24_mindware_silicon_millennial::BATCH.len()
        + expansion_vol3_pillar13a_openworld_geodesy_geospatial::BATCH.len()
        + expansion_vol3_pillar13b_cosmos_earth_urban::BATCH.len()
        + expansion_vol3_pillar14_life_sciences::BATCH.len()
        + expansion_vol3_pillar15_physics_quantum_robotics::BATCH.len()
        + expansion_vol3_pillar16_math_logic_fab::BATCH.len()
        + expansion_vol3_pillar17_knowledge_ai_vibe::BATCH.len()
        + expansion_vol3_pillar18_governance_privacy_storage::BATCH.len()
        + expansion_vol2_wave12_imaging_3d_surface::BATCH.len()
        + expansion_vol2_wave13_rig_game_vfx_nle::BATCH.len()
        + expansion_vol2_wave14_audio_dtp_cad_hypermedia::BATCH.len()
}>(&[
    expansion_holographic_skl2_and_qualia_bridges::BATCH,
    expansion_multiphase_gtop_p64_ethogram::BATCH,
    expansion_instruments_coop_cardiac_qdnf::BATCH,
    expansion_passivity_ddg_bioacoustics_cof::BATCH,
    expansion_cutaway_vehicle_dca_surfels::BATCH,
    expansion_broadcast_csi_hydrology_office_roto::BATCH,
    expansion_studio_media_navmesh_vbd_rights::BATCH,
    expansion_scientific_qudt::BATCH,
    expansion_laban_choreography::BATCH,
    expansion_p64_and_datacube::BATCH,
    expansion_category_kan::BATCH,
    expansion_tactile_braille::BATCH,
    expansion_continuum_acoustics_and_codecs::BATCH,
    expansion_anatomy_botany_and_cosmos::BATCH,
    expansion_cad_fabrication_and_infrastructure::BATCH,
    expansion_optics_geoscience_and_provenance::BATCH,
    expansion_clinical_biosphere_and_neuro::BATCH,
    expansion_stego_immunology_and_sar::BATCH,
    expansion_semantic_metrology_and_working_set::BATCH,
    expansion_emf_impostor_and_multibackend::BATCH,
    expansion_cad_tsdf_enclosure::BATCH,
    expansion_surface_procedural_and_bake::BATCH,
    expansion_parametric_cad_and_multibody::BATCH,
    expansion_vector_drafting_and_print::BATCH,
    expansion_biosphere_forge_and_provenance::BATCH,
    expansion_domain_codecs_and_studio::BATCH,
    expansion_tier2_containers_and_abi::BATCH,
    expansion_tier2_crypto_governance_and_studio::BATCH,
    expansion_tier3_structural_inverses::BATCH,
    expansion_tier4_formal_and_interchange::BATCH,
    expansion_tier3_adjoint_inverses::BATCH,
    expansion_tier4_multiphysics_clinical_civic::BATCH,
    expansion_tier5_vfx_3dgs_rigging_xr::BATCH,
    expansion_tier5_extreme_physics_and_phonology::BATCH,
    expansion_plenum_pillar19_relativity_astro_eclss::BATCH,
    expansion_plenum_pillar20_emf_haptics_chemosensory::BATCH,
    expansion_plenum_pillar21_materials_fab_energy::BATCH,
    expansion_plenum_pillar22_biomed_omics_sanctuary::BATCH,
    expansion_plenum_pillar23_fiduciary_law_heritage::BATCH,
    expansion_plenum_pillar24_mindware_silicon_millennial::BATCH,
    expansion_vol3_pillar13a_openworld_geodesy_geospatial::BATCH,
    expansion_vol3_pillar13b_cosmos_earth_urban::BATCH,
    expansion_vol3_pillar14_life_sciences::BATCH,
    expansion_vol3_pillar15_physics_quantum_robotics::BATCH,
    expansion_vol3_pillar16_math_logic_fab::BATCH,
    expansion_vol3_pillar17_knowledge_ai_vibe::BATCH,
    expansion_vol3_pillar18_governance_privacy_storage::BATCH,
    expansion_vol2_wave12_imaging_3d_surface::BATCH,
    expansion_vol2_wave13_rig_game_vfx_nle::BATCH,
    expansion_vol2_wave14_audio_dtp_cad_hypermedia::BATCH,
]);

const fn concat_morphisms<const N: usize>(batches: &[&[AgenticMorphismSpec]]) -> [AgenticMorphismSpec; N] {
    let mut out = [base_locus_manifold_radiance_acoustics::BATCH[0]; N];
    let mut offset = 0;
    let mut batch = 0;
    while batch < batches.len() {
        let mut index = 0;
        while index < batches[batch].len() {
            out[offset] = batches[batch][index];
            offset += 1;
            index += 1;
        }
        batch += 1;
    }
    assert!(offset == N);
    out
}

const BASE_MORPHISM_COUNT: usize = 150;
#[allow(long_running_const_eval)]
const ALL_MORPHISMS: [AgenticMorphismSpec; BASE_MORPHISM_COUNT + EXPANSION.len()] = {
    let mut out = [base_locus_manifold_radiance_acoustics::BATCH[0]; BASE_MORPHISM_COUNT + EXPANSION.len()];
    let batches: [&[AgenticMorphismSpec]; 10] = [
        base_locus_manifold_radiance_acoustics::BATCH,
        base_vector_rgba_surface_glyph::BATCH,
        base_layout_color_photo_csg::BATCH,
        base_pbr_emf_geodesy_kinetics_chronicle::BATCH,
        base_discourse_generative_locus_topology::BATCH,
        base_sdf_botany_uv_gi_bidi::BATCH,
        base_diegetic_xpbd_bus_vox0_continuum::BATCH,
        base_anatomy_sketch_bim_materialx::BATCH,
        base_hdr_foliation_fem_garment_clinical::BATCH,
        EXPANSION,
    ];
    let mut idx = 0;
    let mut b = 0;
    while b < batches.len() {
        let slice = batches[b];
        let mut i = 0;
        while i < slice.len() {
            out[idx] = slice[i];
            idx += 1;
            i += 1;
        }
        b += 1;
    }
    assert!(idx == out.len());
    out
};

/// Complete ontological & agentic utility specification for all admitted morphisms.
pub static MORPHISMS: &[AgenticMorphismSpec] = &ALL_MORPHISMS;

/// Resolves any canonical categorical ID or historical `hypermedia.*`/`synth.*` alias
/// to its `AgenticMorphismSpec`.
pub fn resolve_morphism(id: &str) -> Option<&'static AgenticMorphismSpec> {
    MORPHISMS
        .iter()
        .find(|m| m.id == id || m.aliases.contains(&id))
}

/// Resolves any operation identifier to its canonical categorical ID (`hypermedia.<category>.<morphism>`).
pub fn canonical_morphism_id(id: &str) -> Option<&'static str> {
    resolve_morphism(id).map(|m| m.id)
}

/// Physical units and bounds for named morphism arguments, including fields of
/// a legacy ABI argument record.
pub fn morphism_param_qudt_bounds(id: &str) -> &'static [ParamQudtBoundsSpec] {
    const SDF_BRICK_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64(
            "resolution",
            "http://qudt.org/vocab/unit/UNITLESS",
            8.0,
            128.0,
        ),
        ParamQudtBoundsSpec::bounded_f64("padding", "http://qudt.org/vocab/unit/M", 0.01, 10.0),
    ];
    const SDFB_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("resolution", "http://qudt.org/vocab/unit/UNITLESS", 16.0, 128.0),
        ParamQudtBoundsSpec::bounded_f64("padding", "http://qudt.org/vocab/unit/M", 0.000_001_f32 as f64, 10.0),
        ParamQudtBoundsSpec::bounded_f64("narrow_band_voxels", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 16.0),
    ];
    const CUTAWAY_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("slab_thickness_m", "http://qudt.org/vocab/unit/M", 0.0, f64::MAX),
    ];
    const MARINE_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("step_s", "http://qudt.org/vocab/unit/SEC", f64::from_bits(1), 0.25),
    ];
    const DCA_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("step_s", "http://qudt.org/vocab/unit/SEC", f64::from_bits(1), 0.05),
    ];
    const GARMENT_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("step_s", "http://qudt.org/vocab/unit/SEC", 1e-4, 1.0 / 30.0),
        ParamQudtBoundsSpec::bounded_f64("steps", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 128.0),
        ParamQudtBoundsSpec::bounded_f64("iterations", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 32.0),
        ParamQudtBoundsSpec::bounded_f64("max_initial_gap_m", "http://qudt.org/vocab/unit/M", f64::from_bits(1), f64::MAX),
    ];
    const WAVE_SPECTRUM_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("depth_m", "http://qudt.org/vocab/unit/M", 0.05, 12_000.0),
        ParamQudtBoundsSpec::bounded_f64("period_m", "http://qudt.org/vocab/unit/M", 1.0, 100_000.0),
        ParamQudtBoundsSpec::bounded_f64("time_s", "http://qudt.org/vocab/unit/SEC", -1e8, 1e8),
        ParamQudtBoundsSpec::bounded_f64("choppiness", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 2.0),
        ParamQudtBoundsSpec::bounded_f64("whitecap_jacobian", "http://qudt.org/vocab/unit/UNITLESS", 0.05, 0.999),
    ];
    const SURROGATE_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("degree", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 6.0),
    ];
    const ARTHROPOD_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("thin_film_thickness_nm", "http://qudt.org/vocab/unit/NanoM", 40.0, 2500.0),
        ParamQudtBoundsSpec::bounded_f64("stride_length_m", "http://qudt.org/vocab/unit/M", 1.0e-4, 5.0),
    ];
    const SKL2_ENTHESES_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("enthesis_radial_depth_d", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 0.08),
        ParamQudtBoundsSpec::bounded_f64("pulley_glide_radius_m", "http://qudt.org/vocab/unit/M", 1.0e-4, 2.0),
    ];
    const COLLAR_WELD_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("collar_blend_m", "http://qudt.org/vocab/unit/M", 1.0e-4, 2.0),
        ParamQudtBoundsSpec::bounded_f64("pipe_exponent", "http://qudt.org/vocab/unit/UNITLESS", 1.1, 3.5),
    ];
    const MYCELIUM_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("step_length_m", "http://qudt.org/vocab/unit/M", 1.0e-3, 1.0),
        ParamQudtBoundsSpec::bounded_f64("initial_modulus_gpa", "http://qudt.org/vocab/unit/GigaPA", 0.1, 25.0),
    ];
    const SLIME_LICHEN_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("dt_s", "http://qudt.org/vocab/unit/SEC", 1.0e-4, 10.0),
        ParamQudtBoundsSpec::bounded_f64("raindrop_impact_speed_m_s", "http://qudt.org/vocab/unit/M-PER-SEC", 0.0, 20.0),
    ];
    const HYDROMETEOR_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("rainfall_rate_mm_hr", "http://qudt.org/vocab/unit/MilliM-PER-HR", 0.0, 300.0),
        ParamQudtBoundsSpec::bounded_f64("air_temp_c", "http://qudt.org/vocab/unit/DEG_C", -70.0, 60.0),
    ];
    const WIND_FSI_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("air_density_kg_m3", "http://qudt.org/vocab/unit/KiloGM-PER-M3", 0.4, 1.6),
        ParamQudtBoundsSpec::bounded_f64("branch_length_m", "http://qudt.org/vocab/unit/M", 0.1, 40.0),
    ];
    const HYDRO_CAPILLARY_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("water_depth_m", "http://qudt.org/vocab/unit/M", 0.0, 50.0),
        ParamQudtBoundsSpec::bounded_f64("fluid_shear_pa", "http://qudt.org/vocab/unit/PA", 0.0, 100.0),
    ];
    const ATMO_ELECTRO_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("e_field_v_m", "http://qudt.org/vocab/unit/V-PER-M", -2.0e5, 2.0e5),
        ParamQudtBoundsSpec::bounded_f64("wind_u_star_m_s", "http://qudt.org/vocab/unit/M-PER-SEC", 0.0, 5.0),
    ];
    const PYRO_BOTANY_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("fireline_intensity_kw_m", "http://qudt.org/vocab/unit/KiloW-PER-M", 0.0, 1.0e5),
        ParamQudtBoundsSpec::bounded_f64("bark_thickness_m", "http://qudt.org/vocab/unit/M", 0.002, 0.25),
    ];
    const PEDOLOGY_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("foot_radius_m", "http://qudt.org/vocab/unit/M", 0.01, 0.5),
        ParamQudtBoundsSpec::bounded_f64("lift_velocity_m_s", "http://qudt.org/vocab/unit/M-PER-SEC", -2.0, 5.0),
    ];
    const FAUNA_CPG_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("body_mass_kg", "http://qudt.org/vocab/unit/KiloGM", 1.0e-4, 200_000.0),
        ParamQudtBoundsSpec::bounded_f64("forward_speed_m_s", "http://qudt.org/vocab/unit/M-PER-SEC", 0.0, 60.0),
    ];
    const ECO_HORIZONS_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("soil_psi_mpa", "http://qudt.org/vocab/unit/MegaPA", -10.0, 0.0),
        ParamQudtBoundsSpec::bounded_f64("leaf_temp_k", "http://qudt.org/vocab/unit/K", 260.0, 330.0),
    ];
    const TAXA_HOLOSONIC_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("distance_m", "http://qudt.org/vocab/unit/M", 1.0, 10_000.0),
        ParamQudtBoundsSpec::bounded_f64("freq_hz", "http://qudt.org/vocab/unit/HZ", 20.0, 24_000.0),
    ];
    const MY_AGENTS_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("energy_millijoules", "http://qudt.org/vocab/unit/MilliJ", 0.0, 1.0e18),
        ParamQudtBoundsSpec::bounded_f64("compute_seconds", "http://qudt.org/vocab/unit/SEC", 0.0, 1.0e12),
    ];
    const OGG_OPUS_AAC_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("sample_rate_hz", "http://qudt.org/vocab/unit/HZ", 8_000.0, 96_000.0),
        ParamQudtBoundsSpec::bounded_f64("frequency_hz", "http://qudt.org/vocab/unit/HZ", 20.0, 20_000.0),
    ];
    const H264_DNX_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("width", "http://qudt.org/vocab/unit/UNITLESS", 16.0, 1920.0),
        ParamQudtBoundsSpec::bounded_f64("height", "http://qudt.org/vocab/unit/UNITLESS", 16.0, 1080.0),
    ];
    const MPEGTS_MKV_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("frame_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 64.0),
        ParamQudtBoundsSpec::bounded_f64("pts_step_ns", "http://qudt.org/vocab/unit/NanoSEC", 1.0e6, 1.0e9),
    ];
    const TIMELINE_CEA_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("fps", "http://qudt.org/vocab/unit/HZ", 23.0, 60.0),
    ];
    const FIDUCIARY_REVREC_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("recognition_months", "http://qudt.org/vocab/unit/MO", 1.0, 120.0),
        ParamQudtBoundsSpec::bounded_f64("asset_life_months", "http://qudt.org/vocab/unit/MO", 1.0, 600.0),
    ];
    const OFFICE_CODECS_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("flow_blocks", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1.0e6),
    ];
    const XCF_ORA_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("width", "http://qudt.org/vocab/unit/UNITLESS", 4.0, 2048.0),
        ParamQudtBoundsSpec::bounded_f64("height", "http://qudt.org/vocab/unit/UNITLESS", 4.0, 2048.0),
    ];
    const ADSB_AIS_MVT_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("tile_z", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 22.0),
    ];
    const PDF_ACROFORM_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("unembedded_font_count", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1024.0),
    ];
    const ACADEMIC_TEX_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("bib_total_entries", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1.0e5),
    ];
    const DECK_MORPH_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("frame_count", "http://qudt.org/vocab/unit/UNITLESS", 2.0, 60.0),
        ParamQudtBoundsSpec::bounded_f64("progress_t", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1.0),
    ];
    const PDC_DAW_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("sample_rate_hz", "http://qudt.org/vocab/unit/HZ", 8_000.0, 192_000.0),
        ParamQudtBoundsSpec::bounded_f64("tempo_bpm", "http://qudt.org/vocab/unit/UNITLESS", 20.0, 300.0),
        ParamQudtBoundsSpec::bounded_f64("azimuth_deg", "http://qudt.org/vocab/unit/DEG", -180.0, 180.0),
        ParamQudtBoundsSpec::bounded_f64("elevation_deg", "http://qudt.org/vocab/unit/DEG", -90.0, 90.0),
    ];
    const RF_CSI_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("carrier_freq_hz", "http://qudt.org/vocab/unit/HZ", 1.0e8, 1.0e11),
        ParamQudtBoundsSpec::bounded_f64("sampling_rate_hz", "http://qudt.org/vocab/unit/HZ", 10.0, 2000.0),
        ParamQudtBoundsSpec::bounded_f64("peak_velocity_m_s", "http://qudt.org/vocab/unit/M-PER-SEC", 0.0, 20.0),
    ];
    const DISTORT_32F_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("target_width", "http://qudt.org/vocab/unit/UNITLESS", 4.0, 1024.0),
        ParamQudtBoundsSpec::bounded_f64("target_height", "http://qudt.org/vocab/unit/UNITLESS", 4.0, 1024.0),
        ParamQudtBoundsSpec::bounded_f64("blur_sigma", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 16.0),
    ];
    const SHAPE_BUILDER_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("grid_spacing", "http://qudt.org/vocab/unit/UNITLESS", 0.5, 256.0),
        ParamQudtBoundsSpec::bounded_f64("simplify_tolerance", "http://qudt.org/vocab/unit/UNITLESS", 0.05, 64.0),
    ];
    const VECTOR_GPU_PROFILE_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("width", "http://qudt.org/vocab/unit/UNITLESS", 16.0, 2048.0),
        ParamQudtBoundsSpec::bounded_f64("height", "http://qudt.org/vocab/unit/UNITLESS", 16.0, 2048.0),
        ParamQudtBoundsSpec::bounded_f64("tile_size", "http://qudt.org/vocab/unit/UNITLESS", 8.0, 64.0),
    ];
    const STUDIO_PREVIEW_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("sample_rate_hz", "http://qudt.org/vocab/unit/HZ", 8_000.0, 192_000.0),
        ParamQudtBoundsSpec::bounded_f64("max_duration_s", "http://qudt.org/vocab/unit/SEC", 0.01, 30.0),
        ParamQudtBoundsSpec::bounded_f64("max_peak_dbfs", "http://qudt.org/vocab/unit/DECIBEL", -60.0, 0.0),
    ];
    const QAP_PACK_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("entry_align_bytes", "http://qudt.org/vocab/unit/BYTE", 64.0, 4096.0),
    ];
    const QAR_ARCHIVE_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("sentinel_ceiling_bytes", "http://qudt.org/vocab/unit/BYTE", 0.0, 44_040_192.0),
        ParamQudtBoundsSpec::bounded_f64("version_sequence", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 1_000_000.0),
    ];
    const QNF_BUNDLE_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("route_hop_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 16.0),
    ];
    const SHAMIR_Q42J_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("threshold_k", "http://qudt.org/vocab/unit/UNITLESS", 2.0, 16.0),
        ParamQudtBoundsSpec::bounded_f64("total_shares_n", "http://qudt.org/vocab/unit/UNITLESS", 2.0, 32.0),
    ];
    const HCF_YAML_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("namespace_id", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 1_000_000.0),
    ];
    const ABI_AUDIT_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("max_manifest_bytes", "http://qudt.org/vocab/unit/BYTE", 1.0, 8_388_608.0),
    ];
    // Core baseline QUDT v3.5.3 ABI hygiene bounds
    const FPS_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("fps", "http://qudt.org/vocab/unit/HZ", 1.0, 240.0),
    ];
    const TARGET_FPS_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("target_fps", "http://qudt.org/vocab/unit/HZ", 1.0, 240.0),
        ParamQudtBoundsSpec::bounded_f64("frame_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 256.0),
    ];
    const ANATOMY_RAY_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("max_dist", "http://qudt.org/vocab/unit/M", 1.0e-4, 1000.0),
    ];
    const SWEEP_PROFILE_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("width", "http://qudt.org/vocab/unit/M", 1.0e-4, 1000.0),
        ParamQudtBoundsSpec::bounded_f64("height", "http://qudt.org/vocab/unit/M", 1.0e-4, 1000.0),
        ParamQudtBoundsSpec::bounded_f64("length", "http://qudt.org/vocab/unit/M", 1.0e-4, 1000.0),
    ];
    const PBR_BAKE_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("resolution", "http://qudt.org/vocab/unit/UNITLESS", 8.0, 2048.0),
        ParamQudtBoundsSpec::bounded_f64("samples", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 256.0),
    ];
    const SIM_ZONE_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("dt", "http://qudt.org/vocab/unit/SEC", 1.0e-4, 1.0),
        ParamQudtBoundsSpec::bounded_f64("iterations", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 256.0),
    ];
    const ADVECT_M64_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("grid_side", "http://qudt.org/vocab/unit/UNITLESS", 4.0, 256.0),
        ParamQudtBoundsSpec::bounded_f64("dt", "http://qudt.org/vocab/unit/SEC", 1.0e-4, 10.0),
    ];
    const TERRAMECHANICS_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("contact_width_m", "http://qudt.org/vocab/unit/M", 0.01, 10.0),
        ParamQudtBoundsSpec::bounded_f64("contact_length_m", "http://qudt.org/vocab/unit/M", 0.01, 10.0),
    ];
    const FILLET_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("radius", "http://qudt.org/vocab/unit/M", 1.0e-5, 1000.0),
        ParamQudtBoundsSpec::bounded_f64("segments", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 128.0),
    ];
    const RESAMPLE_LOCUS_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("count", "http://qudt.org/vocab/unit/UNITLESS", 2.0, 4096.0),
        ParamQudtBoundsSpec::bounded_f64("step_length", "http://qudt.org/vocab/unit/M", 1.0e-5, 1000.0),
    ];
    const TRIM_LOCUS_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("start", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1.0),
        ParamQudtBoundsSpec::bounded_f64("end", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1.0),
    ];
    const BEVEL_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("width", "http://qudt.org/vocab/unit/M", 1.0e-5, 100.0),
        ParamQudtBoundsSpec::bounded_f64("segments", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 32.0),
    ];
    const INSET_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("thickness", "http://qudt.org/vocab/unit/M", 1.0e-5, 100.0),
        ParamQudtBoundsSpec::bounded_f64("depth", "http://qudt.org/vocab/unit/M", -100.0, 100.0),
    ];
    const SOLIDIFY_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("thickness", "http://qudt.org/vocab/unit/M", 1.0e-5, 100.0),
        ParamQudtBoundsSpec::bounded_f64("offset", "http://qudt.org/vocab/unit/UNITLESS", -1.0, 1.0),
    ];
    const SUBDIV_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("levels", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 3.0),
        ParamQudtBoundsSpec::bounded_f64("crease", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1.0),
    ];
    const FEM_LBM_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("youngs_modulus_pa", "http://qudt.org/vocab/unit/PA", 1.0, 1.0e13),
        ParamQudtBoundsSpec::bounded_f64("poisson_ratio", "http://qudt.org/vocab/unit/UNITLESS", -0.99, 0.499),
    ];
    const DRAPE_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("dt", "http://qudt.org/vocab/unit/SEC", 1.0e-4, 0.1),
        ParamQudtBoundsSpec::bounded_f64("substeps", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 64.0),
    ];
    const BLOCK_SIM_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("tstop", "http://qudt.org/vocab/unit/SEC", 1.0e-4, 1.0e5),
        ParamQudtBoundsSpec::bounded_f64("dt", "http://qudt.org/vocab/unit/SEC", 1.0e-5, 10.0),
    ];
    const CPM_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("trials", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 100_000.0),
    ];
    const EBU_DAW_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("freq_hz", "http://qudt.org/vocab/unit/HZ", 20.0, 20_000.0),
    ];
    const WIFI_CSI_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("breathing_hz", "http://qudt.org/vocab/unit/HZ", 0.05, 2.0),
        ParamQudtBoundsSpec::bounded_f64("heart_hz", "http://qudt.org/vocab/unit/HZ", 0.4, 4.0),
    ];
    const BIO_CALIBRATE_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("stature_m", "http://qudt.org/vocab/unit/M", 0.3, 2.6),
    ];
    const FRACTURE_RISK_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("required_torque_nm", "http://qudt.org/vocab/unit/N-M", 0.0, 5000.0),
    ];
    const SPRITE_SHEET_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("columns", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 64.0),
        ParamQudtBoundsSpec::bounded_f64("padding", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 64.0),
    ];
    const RAW_HDR_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("width", "http://qudt.org/vocab/unit/UNITLESS", 2.0, 4096.0),
        ParamQudtBoundsSpec::bounded_f64("height", "http://qudt.org/vocab/unit/UNITLESS", 2.0, 4096.0),
    ];
    const CDL_GRADE_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("saturation", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 4.0),
    ];
    const FLEX_GRID_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("container_width", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 16_384.0),
        ParamQudtBoundsSpec::bounded_f64("container_height", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 16_384.0),
    ];
    const VOX0_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("width", "http://qudt.org/vocab/unit/UNITLESS", 4.0, 1024.0),
        ParamQudtBoundsSpec::bounded_f64("height", "http://qudt.org/vocab/unit/UNITLESS", 4.0, 1024.0),
    ];
    const METAMER_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("nullspace_scale", "http://qudt.org/vocab/unit/UNITLESS", -2.0, 2.0),
    ];
    const SKETCH_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("target_length", "http://qudt.org/vocab/unit/M", 1.0e-4, 10_000.0),
    ];
    const BRUSH_EXPAND_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("bristle_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 256.0),
        ParamQudtBoundsSpec::bounded_f64("wetness", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1.0),
    ];
    const FRUSTUM_SYNC_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("rows", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 128.0),
        ParamQudtBoundsSpec::bounded_f64("cols", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 128.0),
    ];
    const DIEGETIC_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("viewport_width", "http://qudt.org/vocab/unit/UNITLESS", 16.0, 4096.0),
        ParamQudtBoundsSpec::bounded_f64("viewport_height", "http://qudt.org/vocab/unit/UNITLESS", 16.0, 4096.0),
    ];
    const PAGED_FOLIATION_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("columns", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 12.0),
    ];
    const XWING_QECP87_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("security_bits", "http://qudt.org/vocab/unit/BIT", 192.0, 256.0),
    ];
    const VAULT_V2_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("slot_payload_bytes", "http://qudt.org/vocab/unit/BYTE", 64.0, 65_536.0),
    ];
    const BFV_CIRCUIT_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("poly_modulus_degree", "http://qudt.org/vocab/unit/UNITLESS", 1024.0, 32_768.0),
    ];
    const TRIAD_DIRECTORY_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("sentinel_ceiling_bytes", "http://qudt.org/vocab/unit/BYTE", 0.0, 44_040_192.0),
    ];
    const METER_4242_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("energy_joules", "http://qudt.org/vocab/unit/J", 0.0, 1.0e12),
        ParamQudtBoundsSpec::bounded_f64("time_seconds", "http://qudt.org/vocab/unit/SEC", 0.0, 1.0e9),
        ParamQudtBoundsSpec::bounded_f64("net_bytes", "http://qudt.org/vocab/unit/BYTE", 0.0, 1.0e15),
    ];
    const COOP_ISO20022_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("quorum_m", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 32.0),
        ParamQudtBoundsSpec::bounded_f64("quorum_n", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 32.0),
    ];
    const POET_GALAXY_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("poincare_curvature", "http://qudt.org/vocab/unit/UNITLESS", -10.0, -0.05),
    ];
    const WELLFAIR_DYAD_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("gestational_age_days", "http://qudt.org/vocab/unit/DAY", 1.0, 300.0),
    ];
    const VISIBLE_HUMAN_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("stature_mm", "http://qudt.org/vocab/unit/MilliM", 400.0, 2500.0),
    ];
    const RPPG_EVM_PAD_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("simulated_pulse_bpm", "http://qudt.org/vocab/unit/BEAT-PER-MIN", 30.0, 240.0),
        ParamQudtBoundsSpec::bounded_f64("fps_hz", "http://qudt.org/vocab/unit/HZ", 15.0, 120.0),
    ];
    const DOM_AX1_DOSSIER_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("populated_rows", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 193.0),
    ];
    const P64_MOE_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("page_bytes", "http://qudt.org/vocab/unit/BYTE", 4096.0, 65_536.0),
    ];
    const AETHER_HUD_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("ui_node_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 256.0),
        ParamQudtBoundsSpec::bounded_f64("holo_glyph_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 64.0),
    ];
    const COLAB_WAVE_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("replay_abs_tol", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 0.1),
    ];
    const SVG_IMPORT_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("tolerance_px", "http://qudt.org/vocab/unit/UNITLESS", 1.0e-4, 10.0),
    ];
    const DECOMPILE_10D_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("max_ring_bytes", "http://qudt.org/vocab/unit/BYTE", 1024.0, 134_217_728.0),
    ];
    const DECOMPILE_M64_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("grid_width", "http://qudt.org/vocab/unit/UNITLESS", 2.0, 256.0),
        ParamQudtBoundsSpec::bounded_f64("grid_height", "http://qudt.org/vocab/unit/UNITLESS", 2.0, 256.0),
    ];
    const DECOMPILE_EMF_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("brick_dim", "http://qudt.org/vocab/unit/UNITLESS", 2.0, 16.0),
        ParamQudtBoundsSpec::bounded_f64("dipole_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 64.0),
    ];
    const DECODE_QAC_FLAC_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("sample_rate_hz", "http://qudt.org/vocab/unit/HZ", 8000.0, 192_000.0),
        ParamQudtBoundsSpec::bounded_f64("channels", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 16.0),
    ];
    const UNPACK_HMC_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("sentinel_ceiling_bytes", "http://qudt.org/vocab/unit/BYTE", 0.0, 44_040_192.0),
    ];
    const LOTTIE_IMPORT_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("bezier_subdivisions", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 32.0),
    ];
    const MTLX_DECOMPILE_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("materialx_version", "http://qudt.org/vocab/unit/UNITLESS", 1.38, 1.40),
    ];
    const URDF_3MF_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("total_mass_kg", "http://qudt.org/vocab/unit/KiloGM", 0.0, 1.0e6),
    ];
    const IFC43_IMPORT_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("wall_length_m", "http://qudt.org/vocab/unit/M", 0.01, 10_000.0),
    ];
    const INVERT_LUT_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("delta_e2000_max", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 50.0),
        ParamQudtBoundsSpec::bounded_f64("lut_size", "http://qudt.org/vocab/unit/UNITLESS", 3.0, 33.0),
    ];
    const DECOMPILE_DOCS_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("column_gutter_px", "http://qudt.org/vocab/unit/UNITLESS", 2.0, 200.0),
    ];
    const KAN_GTOP_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("fine_scale_layer", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 6.0),
        ParamQudtBoundsSpec::bounded_f64("fine_energy_j", "http://qudt.org/vocab/unit/J", 0.0, 1.0e12),
    ];
    const EGRAPH_SMT_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("egraph_max_iters", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 64.0),
        ParamQudtBoundsSpec::bounded_f64("eclass_cap", "http://qudt.org/vocab/unit/UNITLESS", 16.0, 262_144.0),
    ];
    const OPENUSD_ABC_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("meters_per_unit", "http://qudt.org/vocab/unit/M", 1.0e-4, 1000.0),
    ];
    const SCI_FORMATS_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("sample_rate_hz", "http://qudt.org/vocab/unit/HZ", 1.0, 10_000.0),
        ParamQudtBoundsSpec::bounded_f64("zone_or_channel_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 256.0),
    ];
    const GERBER_SPICE_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("trace_clearance_mm", "http://qudt.org/vocab/unit/MilliM", 0.01, 50.0),
        ParamQudtBoundsSpec::bounded_f64("resistor_ohm", "http://qudt.org/vocab/unit/OHM", 1.0e-3, 1.0e12),
        ParamQudtBoundsSpec::bounded_f64("ac_freq_hz", "http://qudt.org/vocab/unit/HZ", 1.0e-3, 1.0e11),
    ];
    const MUSICXML_MEI_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("divisions_per_quarter", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 960.0),
    ];
    const NURBS_AP242_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("tessellation_steps", "http://qudt.org/vocab/unit/UNITLESS", 2.0, 64.0),
        ParamQudtBoundsSpec::bounded_f64("pmi_flatness_tol_mm", "http://qudt.org/vocab/unit/MilliM", 1.0e-4, 10.0),
    ];
    const ARROW_PARQUET_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("predicate_min_val", "http://qudt.org/vocab/unit/UNITLESS", -1.0e12, 1.0e12),
    ];
    const PRB_SVBRDF_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("target_sdf_displacement_m", "http://qudt.org/vocab/unit/M", -0.5, 0.5),
        ParamQudtBoundsSpec::bounded_f64("target_roughness", "http://qudt.org/vocab/unit/UNITLESS", 0.04, 1.0),
    ];
    const AVM_FDTD_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("freq_ghz", "http://qudt.org/vocab/unit/GigaHZ", 0.1, 300.0),
        ParamQudtBoundsSpec::bounded_f64("eps_max", "http://qudt.org/vocab/unit/UNITLESS", 1.5, 100.0),
    ];
    const ILRMA_RIR_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("sample_rate_hz", "http://qudt.org/vocab/unit/HZ", 8000.0, 96_000.0),
        ParamQudtBoundsSpec::bounded_f64("room_length_m", "http://qudt.org/vocab/unit/M", 1.5, 50.0),
    ];
    const NS_CONTACT_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("kinematic_viscosity_m2_s", "http://qudt.org/vocab/unit/M2-PER-SEC", 1.0e-6, 10.0),
        ParamQudtBoundsSpec::bounded_f64("normal_load_n", "http://qudt.org/vocab/unit/N", 0.1, 1.0e6),
    ];
    const VISCO_FWI_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("target_vp_m_s", "http://qudt.org/vocab/unit/M-PER-SEC", 500.0, 9000.0),
        ParamQudtBoundsSpec::bounded_f64("freq_high_hz", "http://qudt.org/vocab/unit/HZ", 2.0, 200.0),
    ];
    const SIMP_EIGEN_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("youngs_modulus_gpa", "http://qudt.org/vocab/unit/GigaPA", 0.1, 500.0),
        ParamQudtBoundsSpec::bounded_f64("max_overhang_deg", "http://qudt.org/vocab/unit/DEG", 15.0, 80.0),
    ];
    const TRACT_PATCH_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("target_f0_hz", "http://qudt.org/vocab/unit/HZ", 50.0, 1200.0),
        ParamQudtBoundsSpec::bounded_f64("target_f1_hz", "http://qudt.org/vocab/unit/HZ", 200.0, 1500.0),
    ];
    const GRAMMAR_ALLOM_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("parent_radius_m", "http://qudt.org/vocab/unit/M", 0.001, 5.0),
        ParamQudtBoundsSpec::bounded_f64("crown_height_m", "http://qudt.org/vocab/unit/M", 0.5, 120.0),
    ];
    const CNC_DEXEL_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("stock_mm", "http://qudt.org/vocab/unit/MilliM", 5.0, 1000.0),
        ParamQudtBoundsSpec::bounded_f64("cutter_diameter_mm", "http://qudt.org/vocab/unit/MilliM", 0.5, 100.0),
    ];
    const FORCEFIELD_KINETICS_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("target_r0_nm", "http://qudt.org/vocab/unit/NanoM", 0.05, 0.5),
        ParamQudtBoundsSpec::bounded_f64("target_ea_kj_mol", "http://qudt.org/vocab/unit/KiloJ-PER-MOL", 1.0, 500.0),
    ];
    const RNEA_MOCAP_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("body_mass_kg", "http://qudt.org/vocab/unit/KiloGM", 2.0, 400.0),
        ParamQudtBoundsSpec::bounded_f64("segment_length_m", "http://qudt.org/vocab/unit/M", 0.05, 2.0),
    ];
    const INV_MATGRAPH_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("target_roughness", "http://qudt.org/vocab/unit/UNITLESS", 0.04, 1.0),
        ParamQudtBoundsSpec::bounded_f64("target_micro_scale", "http://qudt.org/vocab/unit/UNITLESS", 0.5, 20.0),
    ];
    const BOLTZMANN_CRAM_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("beam_energy_mev", "http://qudt.org/vocab/unit/MegaEV", 1.0, 10_000.0),
        ParamQudtBoundsSpec::bounded_f64("decay_time_s", "http://qudt.org/vocab/unit/SEC", 1.0e-3, 1.0e12),
    ];
    const PIC_MHD_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("b_field_t", "http://qudt.org/vocab/unit/T", 1.0e-6, 100.0),
        ParamQudtBoundsSpec::bounded_f64("major_radius_m", "http://qudt.org/vocab/unit/M", 0.1, 50.0),
    ];
    const DFT_3D_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("bond_length_bohr", "http://qudt.org/vocab/unit/UNITLESS", 0.4, 8.0),
        ParamQudtBoundsSpec::bounded_f64("diis_damping", "http://qudt.org/vocab/unit/UNITLESS", 0.05, 1.0),
    ];
    const MD_PME_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("temperature_k", "http://qudt.org/vocab/unit/K", 10.0, 4000.0),
        ParamQudtBoundsSpec::bounded_f64("box_nm", "http://qudt.org/vocab/unit/NanoM", 0.5, 50.0),
    ];
    const CLINICAL_RECON_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("voxel_spacing_mm", "http://qudt.org/vocab/unit/MilliM", 0.1, 10.0),
    ];
    const HINES_NEURO_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("dt_ms", "http://qudt.org/vocab/unit/MilliSEC", 0.005, 1.0),
        ParamQudtBoundsSpec::bounded_f64("ephaptic_coupling_mv", "http://qudt.org/vocab/unit/MilliV", -10.0, 10.0),
    ];
    const WBPBPK_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("iv_dose_mg", "http://qudt.org/vocab/unit/MilliGM", 0.01, 50_000.0),
        ParamQudtBoundsSpec::bounded_f64("horizon_hours", "http://qudt.org/vocab/unit/HR", 0.25, 240.0),
    ];
    const MORPHO_BIO_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("growth_factor_g", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 4.0),
        ParamQudtBoundsSpec::bounded_f64("hill_n", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 6.0),
    ];
    const WOUND_SEIR_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("wound_radius_mm", "http://qudt.org/vocab/unit/MilliM", 0.5, 100.0),
        ParamQudtBoundsSpec::bounded_f64("healing_days", "http://qudt.org/vocab/unit/DAY", 1.0, 180.0),
    ];
    const RESECTION_SUTURE_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("cautery_power_w", "http://qudt.org/vocab/unit/W", 0.0, 200.0),
        ParamQudtBoundsSpec::bounded_f64("suture_tension_n", "http://qudt.org/vocab/unit/N", 0.1, 80.0),
    ];
    const MOLDFLOW_CFRP_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("melt_temp_k", "http://qudt.org/vocab/unit/K", 350.0, 750.0),
        ParamQudtBoundsSpec::bounded_f64("packing_pressure_mpa", "http://qudt.org/vocab/unit/MegaPA", 1.0, 300.0),
    ];
    const CAM_5AXIS_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("cutter_diameter_mm", "http://qudt.org/vocab/unit/MilliM", 0.5, 100.0),
        ParamQudtBoundsSpec::bounded_f64("lead_angle_deg", "http://qudt.org/vocab/unit/DEG", 0.0, 45.0),
    ];
    const GLACIOLOGY_OKADA_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("ice_thickness_m", "http://qudt.org/vocab/unit/M", 10.0, 5000.0),
        ParamQudtBoundsSpec::bounded_f64("fault_dip_deg", "http://qudt.org/vocab/unit/DEG", 5.0, 89.0),
    ];
    const TRAFFIC_EPANET_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("pipe_diameter_m", "http://qudt.org/vocab/unit/M", 0.02, 5.0),
        ParamQudtBoundsSpec::bounded_f64("wave_celerity_m_s", "http://qudt.org/vocab/unit/M-PER-SEC", 100.0, 1500.0),
    ];
    const UEB_BT1702_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("peak_luminance_nits", "http://qudt.org/vocab/unit/CD-PER-M2", 10.0, 10_000.0),
        ParamQudtBoundsSpec::bounded_f64("flash_rate_hz", "http://qudt.org/vocab/unit/HZ", 0.0, 60.0),
    ];
    const SFM_SLAM_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("rolling_shutter_ms", "http://qudt.org/vocab/unit/MilliSEC", 0.0, 40.0),
        ParamQudtBoundsSpec::bounded_f64("focal_px", "http://qudt.org/vocab/unit/UNITLESS", 50.0, 10_000.0),
    ];
    const CHROMA_DEEP_EXR_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("despill_strength", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1.0),
        ParamQudtBoundsSpec::bounded_f64("deep_thickness_m", "http://qudt.org/vocab/unit/M", 0.01, 100.0),
    ];
    const PATCHMATCH_POISSON_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("poisson_iterations", "http://qudt.org/vocab/unit/UNITLESS", 2.0, 200.0),
    ];
    const FREQSEP_LIQUIFY_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("warp_strength", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 0.45),
        ParamQudtBoundsSpec::bounded_f64("high_freq_gain", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 3.0),
    ];
    const OPTFLOW_DEFLICKER_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("retime_factor", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 16.0),
    ];
    const SPLATS_3DGS_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("opacity_prune_threshold", "http://qudt.org/vocab/unit/UNITLESS", 0.001, 0.5),
    ];
    const SVGF_DENOISE_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("atrous_levels", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 5.0),
    ];
    const QUAD_CSG_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("target_quad_edge_m", "http://qudt.org/vocab/unit/M", 0.002, 2.0),
        ParamQudtBoundsSpec::bounded_f64("smooth_fillet_radius_m", "http://qudt.org/vocab/unit/M", 0.001, 1.0),
    ];
    const DQS_JIGGLE_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("twist_angle_deg", "http://qudt.org/vocab/unit/DEG", -360.0, 360.0),
        ParamQudtBoundsSpec::bounded_f64("blend_weight", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1.0),
    ];
    const VISEME_FACS_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("fps", "http://qudt.org/vocab/unit/HZ", 12.0, 120.0),
    ];
    const RBD_GLUE_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("impact_impulse_ns", "http://qudt.org/vocab/unit/N-SEC", 0.1, 1.0e6),
        ParamQudtBoundsSpec::bounded_f64("glue_strength_n", "http://qudt.org/vocab/unit/N", 0.1, 1.0e6),
    ];
    const MODAL_GRANULAR_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("fundamental_hz", "http://qudt.org/vocab/unit/HZ", 20.0, 4000.0),
        ParamQudtBoundsSpec::bounded_f64("duration_s", "http://qudt.org/vocab/unit/SEC", 0.05, 4.0),
    ];
    const SOFA_ADM_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("azimuth_deg", "http://qudt.org/vocab/unit/DEG", -180.0, 180.0),
        ParamQudtBoundsSpec::bounded_f64("head_radius_m", "http://qudt.org/vocab/unit/M", 0.05, 0.14),
    ];
    const OPENTYPE_COLRV1_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("units_per_em", "http://qudt.org/vocab/unit/UNITLESS", 16.0, 16_384.0),
        ParamQudtBoundsSpec::bounded_f64("wght_default", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 1000.0),
    ];
    const EPUB3_SMIL_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("wcag_version", "http://qudt.org/vocab/unit/UNITLESS", 2.0, 3.0),
    ];
    const OPENXR_FOVEA_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("fovea_inner_deg", "http://qudt.org/vocab/unit/DEG", 2.0, 45.0),
        ParamQudtBoundsSpec::bounded_f64("refresh_hz", "http://qudt.org/vocab/unit/HZ", 45.0, 240.0),
    ];
    const COMBUSTION_SOOT_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("ambient_temp_k", "http://qudt.org/vocab/unit/K", 200.0, 1200.0),
        ParamQudtBoundsSpec::bounded_f64("equivalence_ratio_phi", "http://qudt.org/vocab/unit/UNITLESS", 0.2, 3.0),
    ];
    const VISCOELASTIC_CH_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("relaxation_time_s", "http://qudt.org/vocab/unit/SEC", 1.0e-4, 100.0),
        ParamQudtBoundsSpec::bounded_f64("yield_stress_pa", "http://qudt.org/vocab/unit/PA", 0.0, 1.0e5),
    ];
    const KERR_GRRT_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("kerr_spin_a_over_m", "http://qudt.org/vocab/unit/UNITLESS", -0.998, 0.998),
        ParamQudtBoundsSpec::bounded_f64("inclination_deg", "http://qudt.org/vocab/unit/DEG", 0.0, 90.0),
    ];
    const LINDBLAD_MPS_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("t1_us", "http://qudt.org/vocab/unit/MicroSEC", 0.1, 1.0e6),
        ParamQudtBoundsSpec::bounded_f64("mps_bond_dim_chi", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 256.0),
    ];
    const IPA_TKBC_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("base_f0_hz", "http://qudt.org/vocab/unit/HZ", 60.0, 500.0),
    ];
    const REL_FRAMES_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("orbital_radius_m", "http://qudt.org/vocab/unit/M", 1.0e5, 1.0e16),
        ParamQudtBoundsSpec::bounded_f64("duration_s", "http://qudt.org/vocab/unit/SEC", 1.0e-3, 3.15576e9),
    ];
    const CR3BP_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("mass_ratio_mu", "http://qudt.org/vocab/unit/UNITLESS", 1.0e-7, 0.5),
    ];
    const MINKOWSKI_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("spatial_separation_m", "http://qudt.org/vocab/unit/M", 0.0, 1.0e18),
    ];
    const ABERRATION_EMF_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("beta_v_over_c", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 0.9999),
        ParamQudtBoundsSpec::bounded_f64("rest_wavelength_nm", "http://qudt.org/vocab/unit/NanoM", 0.01, 1.0e9),
    ];
    const CCSDS_BP7_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("polar_block_len", "http://qudt.org/vocab/unit/UNITLESS", 64.0, 4096.0),
        ParamQudtBoundsSpec::bounded_f64("one_way_light_time_s", "http://qudt.org/vocab/unit/SEC", 0.001, 1.0e9),
    ];
    const IAU_GEODESY_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("latitude_deg", "http://qudt.org/vocab/unit/DEG", -90.0, 90.0),
        ParamQudtBoundsSpec::bounded_f64("altitude_m", "http://qudt.org/vocab/unit/M", -20_000.0, 1.0e8),
    ];
    const GPR_VOLATILES_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("radar_freq_mhz", "http://qudt.org/vocab/unit/MegaHZ", 1.0, 3_000.0),
        ParamQudtBoundsSpec::bounded_f64("surface_temp_k", "http://qudt.org/vocab/unit/K", 15.0, 450.0),
    ];
    const ECLSS_TWIN_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("mission_days", "http://qudt.org/vocab/unit/DAY", 1.0, 36_500.0),
        ParamQudtBoundsSpec::bounded_f64("heat_load_w", "http://qudt.org/vocab/unit/W", 100.0, 5.0e7),
    ];
    const EM8_LINK_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("carrier_freq_ghz", "http://qudt.org/vocab/unit/GigaHZ", 1.0e-4, 1.0e6),
        ParamQudtBoundsSpec::bounded_f64("link_distance_km", "http://qudt.org/vocab/unit/KiloM", 0.001, 1.0e9),
    ];
    const SLM_CGH_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("wavelength_nm", "http://qudt.org/vocab/unit/NanoM", 200.0, 20_000.0),
        ParamQudtBoundsSpec::bounded_f64("pixel_pitch_um", "http://qudt.org/vocab/unit/MicroM", 1.0, 100.0),
    ];
    const BSDF_SPD_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("illuminant_temp_k", "http://qudt.org/vocab/unit/K", 1500.0, 25_000.0),
    ];
    const ULTRASONIC_HAPTIC_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("carrier_freq_hz", "http://qudt.org/vocab/unit/HZ", 20_000.0, 100_000.0),
        ParamQudtBoundsSpec::bounded_f64("focal_z_m", "http://qudt.org/vocab/unit/M", 0.03, 1.50),
    ];
    const TRIBOLOGY_INFRA_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("roughness_ra_um", "http://qudt.org/vocab/unit/MicroM", 0.05, 5_000.0),
        ParamQudtBoundsSpec::bounded_f64("infrasound_freq_hz", "http://qudt.org/vocab/unit/HZ", 0.05, 19.99),
    ];
    const GCMS_KOVATS_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("retention_time_min", "http://qudt.org/vocab/unit/MIN", 0.1, 240.0),
    ];
    const VOC_PLUME_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("wind_speed_m_s", "http://qudt.org/vocab/unit/M-PER-SEC", 0.1, 80.0),
        ParamQudtBoundsSpec::bounded_f64("downwind_distance_m", "http://qudt.org/vocab/unit/M", 1.0, 50_000.0),
    ];
    const GPCR_CHEMO_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("molecular_weight_da", "http://qudt.org/vocab/unit/DALTON", 16.0, 1_200.0),
    ];
    const BANDS_PHONON_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("hopping_t_ev", "http://qudt.org/vocab/unit/EV", 0.05, 20.0),
        ParamQudtBoundsSpec::bounded_f64("temperature_k", "http://qudt.org/vocab/unit/K", 1.0, 5_000.0),
    ];
    const ENDF6_M64_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("resonance_energy_ev", "http://qudt.org/vocab/unit/EV", 0.01, 1.0e6),
        ParamQudtBoundsSpec::bounded_f64("temperature_k", "http://qudt.org/vocab/unit/K", 1.0, 10_000.0),
    ];
    const FGM_ISRU_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("part_height_mm", "http://qudt.org/vocab/unit/MilliM", 0.5, 2_000.0),
        ParamQudtBoundsSpec::bounded_f64("laser_power_w", "http://qudt.org/vocab/unit/W", 10.0, 50_000.0),
    ];
    const GDSII_OPC_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("feature_width_nm", "http://qudt.org/vocab/unit/NanoM", 2.0, 100_000.0),
        ParamQudtBoundsSpec::bounded_f64("litho_wavelength_nm", "http://qudt.org/vocab/unit/NanoM", 13.5, 436.0),
    ];
    const DC48V_MPPT_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("bus_nominal_v", "http://qudt.org/vocab/unit/V", 12.0, 800.0),
        ParamQudtBoundsSpec::bounded_f64("load_power_w", "http://qudt.org/vocab/unit/W", 1.0, 1.0e6),
    ];
    const BATTERY_EIS_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("nominal_capacity_ah", "http://qudt.org/vocab/unit/A-HR", 0.1, 10_000.0),
        ParamQudtBoundsSpec::bounded_f64("probe_freq_hz", "http://qudt.org/vocab/unit/HZ", 1.0e-3, 1.0e5),
    ];
    const PINCH_HEX_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("delta_t_min_k", "http://qudt.org/vocab/unit/K", 1.0, 200.0),
    ];
    const NDT_NIYAMA_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("part_span_mm", "http://qudt.org/vocab/unit/MilliM", 2.0, 10_000.0),
    ];
    const EPIGENOMICS_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("chronological_age_yr", "http://qudt.org/vocab/unit/YR", 0.0, 130.0),
    ];
    const HD_EMG_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("sample_rate_hz", "http://qudt.org/vocab/unit/HZ", 250.0, 10_000.0),
    ];
    const MSK_CAL_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("subject_stature_m", "http://qudt.org/vocab/unit/M", 0.45, 2.50),
        ParamQudtBoundsSpec::bounded_f64("subject_mass_kg", "http://qudt.org/vocab/unit/KiloGM", 2.5, 300.0),
    ];
    const WATERSHED_EDNA_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("soil_capacity_mm", "http://qudt.org/vocab/unit/MilliM", 10.0, 2_000.0),
    ];
    const ZK_BIO_ANCHOR_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("error_tolerance_bits", "http://qudt.org/vocab/unit/BIT", 1.0, 64.0),
    ];
    const ANTI_SURV_SHACL_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("violation_limit", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 0.0),
    ];
    const BC_GENOMICS_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("benefit_sharing_bps", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 10_000.0),
    ];
    const SPACEFLIGHT_BIO_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("mission_days", "http://qudt.org/vocab/unit/DAY", 1.0, 3_650.0),
    ];
    const STATUTE_Q42_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("sentinel_budget_mib", "http://qudt.org/vocab/unit/MebiBYTE", 1.0, 42.0),
    ];
    const FIDUCIARY_GUARD_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("delegation_ttl_hours", "http://qudt.org/vocab/unit/HR", 0.0, 8_760.0),
    ];
    const PQ_VC_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("persona_isolation", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 1.0),
    ];
    const RECOUPMENT_SM_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("obligation_pool_target_units", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 1.0e12),
    ];
    const SBOM_HBOM_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("software_crate_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 100_000.0),
    ];
    const POLYCENTRIC_LEX_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("english_pivot_allowed", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 0.0),
    ];
    const ORAL_HISTORY_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("duration_s", "http://qudt.org/vocab/unit/SEC", 0.1, 86_400.0),
    ];
    const TREATY_ESCROW_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("allocated_quota_units", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 1.0e12),
    ];
    const PULSE_AURA_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("tick_budget", "http://qudt.org/vocab/unit/UNITLESS", 10.0, 50_000_000.0),
    ];
    const SNN_P64_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("dt_ms", "http://qudt.org/vocab/unit/MilliSEC", 0.05, 5.0),
    ];
    const NEUROSYM_Q42_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("conformal_alpha", "http://qudt.org/vocab/unit/UNITLESS", 0.001, 0.50),
    ];
    const ANVIL_FPGA_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("clock_period_ns", "http://qudt.org/vocab/unit/NanoSEC", 0.5, 10_000.0),
    ];
    const ANVIL_QASM3_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("qubit_budget", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 10_000.0),
    ];
    const DNA_FOUNTAIN_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("gc_content_pct", "http://qudt.org/vocab/unit/PERCENT", 45.0, 55.0),
    ];
    const QUARTZ_5D_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("voxel_pitch_um", "http://qudt.org/vocab/unit/MicroM", 0.2, 20.0),
        ParamQudtBoundsSpec::bounded_f64("wafer_diameter_mm", "http://qudt.org/vocab/unit/MilliM", 5.0, 300.0),
    ];
    const MILLENNIAL_BOOT_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("decoder_binary_bytes", "http://qudt.org/vocab/unit/BYTE", 64.0, 32_768.0),
    ];
    const VOL3_P13_629_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("origin_lat_deg", "http://qudt.org/vocab/unit/DEG", -90.0, 90.0),
        ParamQudtBoundsSpec::bounded_f64("origin_lon_deg", "http://qudt.org/vocab/unit/DEG", -180.0, 180.0),
    ];
    const VOL3_P13_630_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("planet_radius_m", "http://qudt.org/vocab/unit/M", 1000.0, 1.0e9),
        ParamQudtBoundsSpec::bounded_f64("observer_altitude_m", "http://qudt.org/vocab/unit/M", 0.05, 5.0e7),
    ];
    const VOL3_P13_631_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("observer_speed_m_s", "http://qudt.org/vocab/unit/SEC", 0.0, 10000.0),
        ParamQudtBoundsSpec::bounded_f64("cell_size_m", "http://qudt.org/vocab/unit/M", 8.0, 100000.0),
    ];
    const VOL3_P13_632_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("near_entities", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 10000.0),
        ParamQudtBoundsSpec::bounded_f64("far_entities", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 100000.0),
    ];
    const VOL3_P13_633_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("entity_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 100000.0),
        ParamQudtBoundsSpec::bounded_f64("lease_epoch", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 1000000000.0),
    ];
    const VOL3_P13_634_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("rtt_ms", "http://qudt.org/vocab/unit/MilliSEC", 1.0, 2000.0),
        ParamQudtBoundsSpec::bounded_f64("tick_hz", "http://qudt.org/vocab/unit/HZ", 10.0, 240.0),
    ];
    const VOL3_P13_635_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("local_ops", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1000000.0),
        ParamQudtBoundsSpec::bounded_f64("remote_ops", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1000000.0),
    ];
    const VOL3_P13_636_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("observed_speed_m_s", "http://qudt.org/vocab/unit/SEC", 0.0, 10000.0),
        ParamQudtBoundsSpec::bounded_f64("max_allowed_speed_m_s", "http://qudt.org/vocab/unit/SEC", 0.1, 10000.0),
    ];
    const VOL3_P13_637_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("speaker_distance_m", "http://qudt.org/vocab/unit/M", 0.1, 2000.0),
        ParamQudtBoundsSpec::bounded_f64("wall_occlusion_db", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 60.0),
    ];
    const VOL3_P13_638_BOUNDS: &[ParamQudtBoundsSpec] = &[ParamQudtBoundsSpec::bounded_f64("deterministic", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 1.0)];
    const VOL3_P13_639_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("initial_population", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 1.0e7),
        ParamQudtBoundsSpec::bounded_f64("carrying_capacity", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 1.0e8),
    ];
    const VOL3_P13_640_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("corridor_length_m", "http://qudt.org/vocab/unit/M", 5.0, 500000.0),
        ParamQudtBoundsSpec::bounded_f64("road_width_m", "http://qudt.org/vocab/unit/M", 1.0, 100.0),
    ];
    const VOL3_P13_641_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("footprint_area_m2", "http://qudt.org/vocab/unit/UNITLESS", 9.0, 100000.0),
        ParamQudtBoundsSpec::bounded_f64("storeys", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 120.0),
    ];
    const VOL3_P13_642_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("precip_mm_hr", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 400.0),
        ParamQudtBoundsSpec::bounded_f64("air_temp_c", "http://qudt.org/vocab/unit/DEG_C", -80.0, 65.0),
    ];
    const VOL3_P13_643_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("ecological_stress", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1.0),
        ParamQudtBoundsSpec::bounded_f64("weather_severity", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1.0),
    ];
    const VOL3_P13_644_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("observer_x_m", "http://qudt.org/vocab/unit/M", -1.0e7, 1.0e7),
        ParamQudtBoundsSpec::bounded_f64("observer_y_m", "http://qudt.org/vocab/unit/M", -1.0e7, 1.0e7),
    ];
    const VOL3_P13_645_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("lat_deg", "http://qudt.org/vocab/unit/DEG", -90.0, 90.0),
        ParamQudtBoundsSpec::bounded_f64("lon_deg", "http://qudt.org/vocab/unit/DEG", -180.0, 180.0),
    ];
    const VOL3_P13_646_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("lidar_elev_m", "http://qudt.org/vocab/unit/M", -11000.0, 9000.0),
        ParamQudtBoundsSpec::bounded_f64("lidar_sigma_m", "http://qudt.org/vocab/unit/M", 0.005, 50.0),
    ];
    const VOL3_P13_647_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("dz_dx", "http://qudt.org/vocab/unit/UNITLESS", -10.0, 10.0),
        ParamQudtBoundsSpec::bounded_f64("dz_dy", "http://qudt.org/vocab/unit/UNITLESS", -10.0, 10.0),
    ];
    const VOL3_P13_648_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("lat_deg", "http://qudt.org/vocab/unit/DEG", -90.0, 90.0),
        ParamQudtBoundsSpec::bounded_f64("lon_deg", "http://qudt.org/vocab/unit/DEG", -180.0, 180.0),
    ];
    const VOL3_P13_649_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("channel_width_m", "http://qudt.org/vocab/unit/M", 1.0, 5000.0),
        ParamQudtBoundsSpec::bounded_f64("curvature_inv_m", "http://qudt.org/vocab/unit/M", 1.0e-6, 0.5),
    ];
    const VOL3_P13_650_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("plate_count", "http://qudt.org/vocab/unit/UNITLESS", 2.0, 64.0),
        ParamQudtBoundsSpec::bounded_f64("convergence_cm_yr", "http://qudt.org/vocab/unit/YR", 0.1, 30.0),
    ];
    const VOL3_P13_651_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("chunk_x", "http://qudt.org/vocab/unit/UNITLESS", 16.0, 4096.0),
        ParamQudtBoundsSpec::bounded_f64("chunk_y", "http://qudt.org/vocab/unit/UNITLESS", 16.0, 4096.0),
    ];
    const VOL3_P13_652_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("min_zoom", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 18.0),
        ParamQudtBoundsSpec::bounded_f64("max_zoom", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 18.0),
    ];
    const VOL3_P13_653_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("observer_height_m", "http://qudt.org/vocab/unit/M", 0.1, 10000.0),
        ParamQudtBoundsSpec::bounded_f64("ridge_height_m", "http://qudt.org/vocab/unit/M", -500.0, 9000.0),
    ];
    const VOL3_P13_654_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("basin_area_km2", "http://qudt.org/vocab/unit/UNITLESS", 0.01, 1.0e7),
        ParamQudtBoundsSpec::bounded_f64("rainfall_mm_hr", "http://qudt.org/vocab/unit/UNITLESS", 0.1, 500.0),
    ];
    const VOL3_P13_655_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("corridor_length_m", "http://qudt.org/vocab/unit/M", 10.0, 500000.0),
        ParamQudtBoundsSpec::bounded_f64("slope_ratio", "http://qudt.org/vocab/unit/UNITLESS", -1.0, 1.0),
    ];
    const VOL3_P13_656_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("gnss_sigma_m", "http://qudt.org/vocab/unit/M", 0.1, 200.0),
        ParamQudtBoundsSpec::bounded_f64("cross_track_err_m", "http://qudt.org/vocab/unit/M", 0.0, 5000.0),
    ];
    const VOL3_P13_657_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("semi_major_au", "http://qudt.org/vocab/unit/UNITLESS", 0.1, 100.0),
        ParamQudtBoundsSpec::bounded_f64("eccentricity", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 0.95),
    ];
    const VOL3_P13_658_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("crater_diameter_m", "http://qudt.org/vocab/unit/M", 1.0, 2.5e6),
        ParamQudtBoundsSpec::bounded_f64("surface_gravity_m_s2", "http://qudt.org/vocab/unit/UNITLESS", 0.001, 50.0),
    ];
    const VOL3_P13_659_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("solar_wind_v_km_s", "http://qudt.org/vocab/unit/SEC", 200.0, 3000.0),
        ParamQudtBoundsSpec::bounded_f64("proton_density_cm3", "http://qudt.org/vocab/unit/UNITLESS", 0.1, 200.0),
    ];
    const VOL3_P13_660_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("planet_radius_rearth", "http://qudt.org/vocab/unit/UNITLESS", 0.2, 30.0),
        ParamQudtBoundsSpec::bounded_f64("star_radius_rsun", "http://qudt.org/vocab/unit/UNITLESS", 0.08, 50.0),
    ];
    const VOL3_P13_661_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("parallax_mas", "http://qudt.org/vocab/unit/UNITLESS", 0.01, 1000.0),
        ParamQudtBoundsSpec::bounded_f64("pm_ra_mas_yr", "http://qudt.org/vocab/unit/YR", -20000.0, 20000.0),
    ];
    const VOL3_P13_662_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("inertia_kg_m2", "http://qudt.org/vocab/unit/UNITLESS", 0.01, 1.0e7),
        ParamQudtBoundsSpec::bounded_f64("slew_angle_deg", "http://qudt.org/vocab/unit/DEG", 0.1, 360.0),
    ];
    const VOL3_P13_663_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("k_sat_m_s", "http://qudt.org/vocab/unit/SEC", 1.0e-10, 1.0),
        ParamQudtBoundsSpec::bounded_f64("matric_head_m", "http://qudt.org/vocab/unit/M", -1000.0, 0.0),
    ];
    const VOL3_P13_664_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("wind_speed_m_s", "http://qudt.org/vocab/unit/SEC", 0.0, 60.0),
        ParamQudtBoundsSpec::bounded_f64("fuel_moisture_pct", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 40.0),
    ];
    const VOL3_P13_665_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("offshore_hs_m", "http://qudt.org/vocab/unit/M", 0.05, 30.0),
        ParamQudtBoundsSpec::bounded_f64("wave_period_s", "http://qudt.org/vocab/unit/SEC", 1.0, 30.0),
    ];
    const VOL3_P13_666_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("air_temp_c", "http://qudt.org/vocab/unit/DEG_C", -50.0, 60.0),
        ParamQudtBoundsSpec::bounded_f64("solar_w_m2", "http://qudt.org/vocab/unit/W-PER-M2", 0.0, 1300.0),
    ];
    const VOL3_P13_667_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("active_c_g_m2", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 50000.0),
        ParamQudtBoundsSpec::bounded_f64("slow_c_g_m2", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 200000.0),
    ];
    const VOL3_P13_668_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("city_distance_km", "http://qudt.org/vocab/unit/KiloM", 0.5, 500.0),
        ParamQudtBoundsSpec::bounded_f64("city_lumen_millions", "http://qudt.org/vocab/unit/UNITLESS", 0.01, 1.0e6),
    ];
    const VOL3_P13_669_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("v_send_pu", "http://qudt.org/vocab/unit/UNITLESS", 0.80, 1.20),
        ParamQudtBoundsSpec::bounded_f64("v_recv_pu", "http://qudt.org/vocab/unit/UNITLESS", 0.80, 1.20),
    ];
    const VOL3_P13_670_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("free_flow_min", "http://qudt.org/vocab/unit/MIN", 0.5, 300.0),
        ParamQudtBoundsSpec::bounded_f64("demand_veh_hr", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 50000.0),
    ];
    const VOL3_P13_671_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("mass_flow_kg_s", "http://qudt.org/vocab/unit/SEC", 0.1, 10000.0),
        ParamQudtBoundsSpec::bounded_f64("t_supply_c", "http://qudt.org/vocab/unit/DEG_C", 5.0, 140.0),
    ];
    const VOL3_P13_672_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("baseline_freq_hz", "http://qudt.org/vocab/unit/HZ", 0.05, 200.0),
        ParamQudtBoundsSpec::bounded_f64("measured_freq_hz", "http://qudt.org/vocab/unit/HZ", 0.05, 200.0),
    ];
    const VOL3_P13_673_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("node_count", "http://qudt.org/vocab/unit/UNITLESS", 2.0, 100000.0),
        ParamQudtBoundsSpec::bounded_f64("avg_edge_m", "http://qudt.org/vocab/unit/M", 5.0, 50000.0),
    ];
    const VOL3_P13_674_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("total_mass_tonnes", "http://qudt.org/vocab/unit/UNITLESS", 0.1, 1.0e7),
        ParamQudtBoundsSpec::bounded_f64("vehicle_cap_tonnes", "http://qudt.org/vocab/unit/UNITLESS", 0.5, 500.0),
    ];
    const VOL3_P13_675_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("wind_stress_pa", "http://qudt.org/vocab/unit/PA", 0.0, 5.0),
        ParamQudtBoundsSpec::bounded_f64("latitude_deg", "http://qudt.org/vocab/unit/DEG", -89.5, 89.5),
    ];
    const VOL3_P13_676_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("wind_u10_m_s", "http://qudt.org/vocab/unit/SEC", 1.0, 60.0),
        ParamQudtBoundsSpec::bounded_f64("fetch_km", "http://qudt.org/vocab/unit/KiloM", 1.0, 10000.0),
    ];
    const VOL3_P13_677_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("pco2_uatm", "http://qudt.org/vocab/unit/UNITLESS", 150.0, 2000.0),
        ParamQudtBoundsSpec::bounded_f64("temp_c", "http://qudt.org/vocab/unit/DEG_C", -2.0, 38.0),
    ];
    const VOL3_P13_678_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("ocean_depth_m", "http://qudt.org/vocab/unit/M", 5.0, 11000.0),
        ParamQudtBoundsSpec::bounded_f64("range_km", "http://qudt.org/vocab/unit/KiloM", 0.1, 20000.0),
    ];
    const VOL3_P13_679_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("pressure_hpa", "http://qudt.org/vocab/unit/UNITLESS", 850.0, 1080.0),
        ParamQudtBoundsSpec::bounded_f64("temp_k", "http://qudt.org/vocab/unit/K", 190.0, 340.0),
    ];
    const VOL3_P13_680_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("cloud_water_g_kg", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 15.0),
        ParamQudtBoundsSpec::bounded_f64("graupel_g_kg", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 20.0),
    ];
    const VOL3_P13_681_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("rain_rate_mm_hr", "http://qudt.org/vocab/unit/UNITLESS", 0.01, 400.0),
        ParamQudtBoundsSpec::bounded_f64("lwc_g_m3", "http://qudt.org/vocab/unit/UNITLESS", 0.01, 10.0),
    ];
    const VOL3_P13_682_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("mean_annual_temp_c", "http://qudt.org/vocab/unit/DEG_C", -40.0, 40.0),
        ParamQudtBoundsSpec::bounded_f64("seasonal_amp_c", "http://qudt.org/vocab/unit/DEG_C", 0.5, 35.0),
    ];
    const VOL3_P13_683_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("dip_deg", "http://qudt.org/vocab/unit/DEG", 0.0, 89.0),
        ParamQudtBoundsSpec::bounded_f64("fault_throw_m", "http://qudt.org/vocab/unit/M", -2000.0, 2000.0),
    ];
    const VOL3_P13_684_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("initial_aperture_mm", "http://qudt.org/vocab/unit/MilliM", 0.02, 50.0),
        ParamQudtBoundsSpec::bounded_f64("pco2_atm", "http://qudt.org/vocab/unit/UNITLESS", 0.0003, 0.2),
    ];
    const VOL3_P13_685_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("slope_deg", "http://qudt.org/vocab/unit/DEG", 1.0, 65.0),
        ParamQudtBoundsSpec::bounded_f64("voellmy_mu", "http://qudt.org/vocab/unit/UNITLESS", 0.02, 1.0),
    ];
    const VOL3_P13_686_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("sio2_wt_pct", "http://qudt.org/vocab/unit/UNITLESS", 30.0, 90.0),
        ParamQudtBoundsSpec::bounded_f64("na2o_k2o_wt_pct", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 20.0),
    ];
    const VOL3_P13_687_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("block_width_m", "http://qudt.org/vocab/unit/M", 20.0, 2000.0),
        ParamQudtBoundsSpec::bounded_f64("block_depth_m", "http://qudt.org/vocab/unit/M", 20.0, 2000.0),
    ];
    const VOL3_P13_688_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("lot_area_m2", "http://qudt.org/vocab/unit/UNITLESS", 30.0, 100000.0),
        ParamQudtBoundsSpec::bounded_f64("boundary_setback_m", "http://qudt.org/vocab/unit/M", 0.5, 100.0),
    ];
    const VOL3_P13_689_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("axial_nodes", "http://qudt.org/vocab/unit/UNITLESS", 3.0, 100000.0),
        ParamQudtBoundsSpec::bounded_f64("mean_step_depth", "http://qudt.org/vocab/unit/UNITLESS", 1.01, 100.0),
    ];
    const VOL3_P14_691_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("residue_count", "http://qudt.org/vocab/unit/UNITLESS", 8.0, 20000.0),
        ParamQudtBoundsSpec::bounded_f64("chain_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 32.0),
    ];
    const VOL3_P14_692_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("delta_h_kj_mol", "http://qudt.org/vocab/unit/UNITLESS", -250.0, 50.0),
        ParamQudtBoundsSpec::bounded_f64("t_delta_s_kj_mol", "http://qudt.org/vocab/unit/UNITLESS", -200.0, 100.0),
    ];
    const VOL3_P14_693_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("vmax_um_s", "http://qudt.org/vocab/unit/SEC", 0.01, 1.0e6),
        ParamQudtBoundsSpec::bounded_f64("substrate_um", "http://qudt.org/vocab/unit/MicroM", 0.0, 1.0e6),
    ];
    const VOL3_P14_694_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("kinesin_speed_um_s", "http://qudt.org/vocab/unit/SEC", 0.01, 10.0),
        ParamQudtBoundsSpec::bounded_f64("track_length_um", "http://qudt.org/vocab/unit/MicroM", 0.1, 100000.0),
    ];
    const VOL3_P14_695_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("cyclin_b_level", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 2.0),
        ParamQudtBoundsSpec::bounded_f64("dna_damage_score", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1.0),
    ];
    const VOL3_P14_696_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("atp_amp_ratio", "http://qudt.org/vocab/unit/UNITLESS", 0.1, 50.0),
        ParamQudtBoundsSpec::bounded_f64("telomere_kb", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 25.0),
    ];
    const VOL3_P14_697_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("read_length_bp", "http://qudt.org/vocab/unit/UNITLESS", 20.0, 100000.0),
        ParamQudtBoundsSpec::bounded_f64("mismatches", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 5000.0),
    ];
    const VOL3_P14_698_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("alt_reads", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 10000.0),
        ParamQudtBoundsSpec::bounded_f64("total_depth", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 10000.0),
    ];
    const VOL3_P14_699_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("unspliced_u", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1.0e6),
        ParamQudtBoundsSpec::bounded_f64("spliced_s", "http://qudt.org/vocab/unit/SEC", 0.0, 1.0e6),
    ];
    const VOL3_P14_700_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("genomic_sep_kb", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 100000.0),
        ParamQudtBoundsSpec::bounded_f64("contact_exponent", "http://qudt.org/vocab/unit/UNITLESS", 0.5, 2.0),
    ];
    const VOL3_P14_701_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("glucose_uptake_mmol_g_h", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 100.0),
        ParamQudtBoundsSpec::bounded_f64("o2_uptake_mmol_g_h", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 200.0),
    ];
    const VOL3_P14_702_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("off_target_mismatches", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 10.0),
    ];
    const VOL3_P14_703_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("ecm_stiffness_kpa", "http://qudt.org/vocab/unit/KiloPA", 0.1, 500.0),
        ParamQudtBoundsSpec::bounded_f64("ec50_kpa", "http://qudt.org/vocab/unit/KiloPA", 0.1, 100.0),
    ];
    const VOL3_P14_704_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("vegf_ng_ml", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 500.0),
        ParamQudtBoundsSpec::bounded_f64("vessel_radius_um", "http://qudt.org/vocab/unit/MicroM", 1.5, 500.0),
    ];
    const VOL3_P14_705_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("seed_cells", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 100000.0),
        ParamQudtBoundsSpec::bounded_f64("doubling_cycles", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 20.0),
    ];
    const VOL3_P14_706_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("initial_kd_nm", "http://qudt.org/vocab/unit/NanoM", 0.01, 1.0e6),
        ParamQudtBoundsSpec::bounded_f64("selection_rounds", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 100.0),
    ];
    const VOL3_P14_707_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("r0_pathogen", "http://qudt.org/vocab/unit/UNITLESS", 0.1, 30.0),
        ParamQudtBoundsSpec::bounded_f64("drug_conc_ug_ml", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 10000.0),
    ];
    const VOL3_P14_708_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("intrinsic_tau_hr", "http://qudt.org/vocab/unit/HR", 22.0, 26.0),
        ParamQudtBoundsSpec::bounded_f64("melanopic_lux", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 100000.0),
    ];
    const VOL3_P14_709_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("heart_rate_bpm", "http://qudt.org/vocab/unit/UNITLESS", 25.0, 240.0),
        ParamQudtBoundsSpec::bounded_f64("stroke_volume_ml", "http://qudt.org/vocab/unit/UNITLESS", 10.0, 220.0),
    ];
    const VOL3_P14_710_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("tidal_vol_ml", "http://qudt.org/vocab/unit/UNITLESS", 100.0, 3000.0),
        ParamQudtBoundsSpec::bounded_f64("resp_rate_bpm", "http://qudt.org/vocab/unit/UNITLESS", 4.0, 60.0),
    ];
    const VOL3_P14_711_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("f_max_n", "http://qudt.org/vocab/unit/N", 10.0, 50000.0),
        ParamQudtBoundsSpec::bounded_f64("activation", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1.0),
    ];
    const VOL3_P14_712_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("carb_g", "http://qudt.org/vocab/unit/GM", 0.0, 500.0),
        ParamQudtBoundsSpec::bounded_f64("fat_g", "http://qudt.org/vocab/unit/GM", 0.0, 300.0),
    ];
    const VOL3_P14_713_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("p_gc_mmhg", "http://qudt.org/vocab/unit/UNITLESS", 20.0, 100.0),
        ParamQudtBoundsSpec::bounded_f64("p_bs_mmhg", "http://qudt.org/vocab/unit/UNITLESS", 5.0, 50.0),
    ];
    const VOL3_P14_714_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("glucose_mg_dl", "http://qudt.org/vocab/unit/UNITLESS", 30.0, 600.0),
        ParamQudtBoundsSpec::bounded_f64("insulin_sensitivity", "http://qudt.org/vocab/unit/UNITLESS", 0.1, 4.0),
    ];
    const VOL3_P14_715_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("metabolic_w", "http://qudt.org/vocab/unit/W", 40.0, 1500.0),
        ParamQudtBoundsSpec::bounded_f64("ambient_c", "http://qudt.org/vocab/unit/DEG_C", -50.0, 60.0),
    ];
    const VOL3_P14_716_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("cortical_drive", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 2.0),
        ParamQudtBoundsSpec::bounded_f64("d1_direct_gain", "http://qudt.org/vocab/unit/UNITLESS", 0.1, 3.0),
    ];
    const VOL3_P14_717_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("luminance_cd_m2", "http://qudt.org/vocab/unit/UNITLESS", 1.0e-5, 1.0e6),
        ParamQudtBoundsSpec::bounded_f64("pupil_diam_mm", "http://qudt.org/vocab/unit/MilliM", 1.5, 8.5),
    ];
    const VOL3_P14_718_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("freq_hz", "http://qudt.org/vocab/unit/HZ", 20.0, 20000.0),
        ParamQudtBoundsSpec::bounded_f64("spl_db", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 130.0),
    ];
    const VOL3_P14_719_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("head_yaw_deg_s", "http://qudt.org/vocab/unit/SEC", -600.0, 600.0),
        ParamQudtBoundsSpec::bounded_f64("muscle_stretch_mm", "http://qudt.org/vocab/unit/MilliM", -50.0, 50.0),
    ];
    const VOL3_P14_720_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("synaptic_glu_um", "http://qudt.org/vocab/unit/MicroM", 0.0, 500.0),
        ParamQudtBoundsSpec::bounded_f64("slow_wave_sleep_frac", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1.0),
    ];
    const VOL3_P14_721_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("reward_prediction_error", "http://qudt.org/vocab/unit/UNITLESS", -2.0, 2.0),
        ParamQudtBoundsSpec::bounded_f64("uncertainty_ne", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1.0),
    ];
    const VOL3_P14_722_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("vcmax_umol_m2_s", "http://qudt.org/vocab/unit/SEC", 5.0, 300.0),
        ParamQudtBoundsSpec::bounded_f64("jmax_umol_m2_s", "http://qudt.org/vocab/unit/SEC", 10.0, 600.0),
    ];
    const VOL3_P14_723_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("soil_psi_mpa", "http://qudt.org/vocab/unit/MegaPA", -8.0, 0.0),
        ParamQudtBoundsSpec::bounded_f64("tree_height_m", "http://qudt.org/vocab/unit/M", 0.2, 120.0),
    ];
    const VOL3_P14_724_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("soil_moisture", "http://qudt.org/vocab/unit/UNITLESS", 0.02, 0.80),
        ParamQudtBoundsSpec::bounded_f64("penetration_mpa", "http://qudt.org/vocab/unit/MegaPA", 0.05, 5.0),
    ];
    const VOL3_P14_725_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("daylength_hr", "http://qudt.org/vocab/unit/HR", 0.0, 24.0),
        ParamQudtBoundsSpec::bounded_f64("chill_hours", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 4000.0),
    ];
    const VOL3_P14_726_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("age_years", "http://qudt.org/vocab/unit/YR", 1.0, 5000.0),
        ParamQudtBoundsSpec::bounded_f64("mean_ring_mm", "http://qudt.org/vocab/unit/MilliM", 0.05, 25.0),
    ];
    const VOL3_P14_727_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("release_height_m", "http://qudt.org/vocab/unit/M", 0.1, 120.0),
        ParamQudtBoundsSpec::bounded_f64("wind_speed_m_s", "http://qudt.org/vocab/unit/SEC", 0.0, 50.0),
    ];
    const VOL3_P14_728_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("body_mass_kg", "http://qudt.org/vocab/unit/KiloGM", 1.0e-6, 200000.0),
    ];
    const VOL3_P14_729_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("assimilation_j_d", "http://qudt.org/vocab/unit/UNITLESS", 0.1, 1.0e8),
        ParamQudtBoundsSpec::bounded_f64("kappa_soma", "http://qudt.org/vocab/unit/UNITLESS", 0.1, 0.99),
    ];
    const VOL3_P14_730_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("body_mass_kg", "http://qudt.org/vocab/unit/KiloGM", 1.0e-5, 150000.0),
        ParamQudtBoundsSpec::bounded_f64("speed_m_s", "http://qudt.org/vocab/unit/SEC", 0.01, 120.0),
    ];
    const VOL3_P14_731_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("ambient_lux", "http://qudt.org/vocab/unit/UNITLESS", 1.0e-4, 150000.0),
    ];
    const VOL3_P14_732_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("body_mass_kg", "http://qudt.org/vocab/unit/KiloGM", 0.005, 10000.0),
        ParamQudtBoundsSpec::bounded_f64("patch_travel_min", "http://qudt.org/vocab/unit/MIN", 0.5, 10000.0),
    ];
    const VOL3_P14_733_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("vocal_tract_cm", "http://qudt.org/vocab/unit/CentiM", 0.2, 200.0),
        ParamQudtBoundsSpec::bounded_f64("luciferin_peak_nm", "http://qudt.org/vocab/unit/NanoM", 420.0, 620.0),
    ];
    const VOL3_P14_734_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("cell_density_cm3", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 1.0e13),
        ParamQudtBoundsSpec::bounded_f64("quorum_threshold_cm3", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 1.0e13),
    ];
    const VOL3_P14_735_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("fiber_intake_g_day", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 200.0),
        ParamQudtBoundsSpec::bounded_f64("butyrate_guild_frac", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1.0),
    ];
    const VOL3_P14_736_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("moi", "http://qudt.org/vocab/unit/UNITLESS", 0.001, 100.0),
        ParamQudtBoundsSpec::bounded_f64("burst_size", "http://qudt.org/vocab/unit/UNITLESS", 2.0, 1000.0),
    ];
    const VOL3_P14_737_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("host_c_export_mg", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 10000.0),
        ParamQudtBoundsSpec::bounded_f64("soil_p_mg_kg", "http://qudt.org/vocab/unit/KiloGM", 0.1, 500.0),
    ];
    const VOL3_P14_738_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("e_acceptor_v", "http://qudt.org/vocab/unit/UNITLESS", -1.0, 1.5),
        ParamQudtBoundsSpec::bounded_f64("e_donor_v", "http://qudt.org/vocab/unit/UNITLESS", -1.0, 1.5),
    ];
    const VOL3_P14_739_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("producer_biomass", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 1.0e9),
        ParamQudtBoundsSpec::bounded_f64("herbivore_biomass", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1.0e9),
    ];
    const VOL3_P14_740_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("phenology_mismatch_days", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 120.0),
        ParamQudtBoundsSpec::bounded_f64("bloom_window_days", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 180.0),
    ];
    const VOL3_P14_741_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("effective_pop_ne", "http://qudt.org/vocab/unit/UNITLESS", 2.0, 1.0e7),
        ParamQudtBoundsSpec::bounded_f64("generations", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 1000.0),
    ];
    const VOL3_P14_742_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("stand_age_yr", "http://qudt.org/vocab/unit/YR", 0.0, 2000.0),
        ParamQudtBoundsSpec::bounded_f64("max_biomass_t_ha", "http://qudt.org/vocab/unit/UNITLESS", 10.0, 2000.0),
    ];
    const VOL3_P14_743_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("biophony_energy", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1.0e6),
        ParamQudtBoundsSpec::bounded_f64("anthrophony_energy", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1.0e6),
    ];
    const VOL3_P14_744_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("leg_length_m", "http://qudt.org/vocab/unit/M", 0.05, 5.0),
        ParamQudtBoundsSpec::bounded_f64("step_height_m", "http://qudt.org/vocab/unit/M", 0.0, 20.0),
    ];
    const VOL3_P14_745_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("hunger_drive", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1.0),
        ParamQudtBoundsSpec::bounded_f64("predator_threat", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1.0),
    ];
    const VOL3_P14_746_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("prior_mean", "http://qudt.org/vocab/unit/UNITLESS", -1.0e6, 1.0e6),
        ParamQudtBoundsSpec::bounded_f64("prior_var", "http://qudt.org/vocab/unit/UNITLESS", 1.0e-6, 1.0e9),
    ];
    const VOL3_P14_747_BOUNDS: &[ParamQudtBoundsSpec] = &[ParamQudtBoundsSpec::bounded_f64("deterministic", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 1.0)];
    const VOL3_P14_748_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("hr_bpm", "http://qudt.org/vocab/unit/UNITLESS", 25.0, 240.0),
        ParamQudtBoundsSpec::bounded_f64("qt_ms", "http://qudt.org/vocab/unit/MilliSEC", 200.0, 700.0),
    ];
    const VOL3_P14_749_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("doppler_shift_hz", "http://qudt.org/vocab/unit/HZ", -50000.0, 50000.0),
        ParamQudtBoundsSpec::bounded_f64("probe_mhz", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 20.0),
    ];
    const VOL3_P14_750_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("target_css_mg_l", "http://qudt.org/vocab/unit/UNITLESS", 0.01, 500.0),
        ParamQudtBoundsSpec::bounded_f64("clearance_l_hr", "http://qudt.org/vocab/unit/HR", 0.05, 100.0),
    ];
    const VOL3_P14_751_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("axial_load_n", "http://qudt.org/vocab/unit/N", 20.0, 5000.0),
        ParamQudtBoundsSpec::bounded_f64("socket_area_cm2", "http://qudt.org/vocab/unit/UNITLESS", 20.0, 2000.0),
    ];
    const VOL3_P14_752_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("target_dose_gy", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 120.0),
        ParamQudtBoundsSpec::bounded_f64("tcd50_gy", "http://qudt.org/vocab/unit/UNITLESS", 5.0, 100.0),
    ];
    const VOL3_P14_753_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("baseline_mean", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 10000.0),
        ParamQudtBoundsSpec::bounded_f64("baseline_sd", "http://qudt.org/vocab/unit/UNITLESS", 0.01, 5000.0),
    ];
    const VOL3_P14_754_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("severity_level", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 5.0),
    ];
    const VOL3_P14_755_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("age_months", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 228.0),
        ParamQudtBoundsSpec::bounded_f64("weight_kg", "http://qudt.org/vocab/unit/KiloGM", 0.4, 150.0),
    ];
    const VOL3_P14_756_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("medication_count", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 50.0),
        ParamQudtBoundsSpec::bounded_f64("acb_score", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 20.0),
    ];
    const VOL3_P14_757_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("doorway_clear_mm", "http://qudt.org/vocab/unit/MilliM", 400.0, 2500.0),
        ParamQudtBoundsSpec::bounded_f64("ramp_rise_mm", "http://qudt.org/vocab/unit/MilliM", 0.0, 3000.0),
    ];
    const VOL3_P14_758_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("household_income_units", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1.0e9),
        ParamQudtBoundsSpec::bounded_f64("eligibility_ceiling_units", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 1.0e9),
    ];
    const VOL3_P14_759_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("strata_count", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 7.0),
        ParamQudtBoundsSpec::bounded_f64("base_yield_t_ha", "http://qudt.org/vocab/unit/UNITLESS", 0.1, 100.0),
    ];
    const VOL3_P14_760_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("pest_density", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 10000.0),
        ParamQudtBoundsSpec::bounded_f64("predator_density", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 5000.0),
    ];
    const VOL3_P14_761_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("p_distance", "http://qudt.org/vocab/unit/UNITLESS", 0.0001, 0.74),
        ParamQudtBoundsSpec::bounded_f64("clock_rate_per_myr", "http://qudt.org/vocab/unit/UNITLESS", 1.0e-6, 1.0),
    ];
    const VOL3_P14_762_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("centroid_size_a", "http://qudt.org/vocab/unit/UNITLESS", 0.1, 100000.0),
        ParamQudtBoundsSpec::bounded_f64("centroid_size_b", "http://qudt.org/vocab/unit/UNITLESS", 0.1, 100000.0),
    ];
    const VOL3_P14_763_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("load_mass_kg", "http://qudt.org/vocab/unit/KiloGM", 0.1, 200.0),
        ParamQudtBoundsSpec::bounded_f64("horiz_cm", "http://qudt.org/vocab/unit/CentiM", 15.0, 100.0),
    ];
    const VOL3_P14_764_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("stature_p5_m", "http://qudt.org/vocab/unit/M", 0.80, 2.20),
        ParamQudtBoundsSpec::bounded_f64("stature_p95_m", "http://qudt.org/vocab/unit/M", 1.00, 2.50),
    ];
    const VOL3_P13_690_BOUNDS: &[ParamQudtBoundsSpec] = &[
        ParamQudtBoundsSpec::bounded_f64("population", "http://qudt.org/vocab/unit/UNITLESS", 10.0, 1.0e7),
        ParamQudtBoundsSpec::bounded_f64("egress_lanes", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 64.0),
    ];

    match canonical_morphism_id(id) {
        Some("hypermedia.manifold.mesh_to_sdf_brick") => SDF_BRICK_BOUNDS,
        Some("hypermedia.manifold.seal_sdf_brick_10d") => SDFB_BOUNDS,
        Some("hypermedia.manifold.configure_interactive_cutaway") => CUTAWAY_BOUNDS,
        Some("hypermedia.kinetics.simulate_vehicle_aero_hydro_6dof") => MARINE_BOUNDS,
        Some("hypermedia.kinetics.solve_multibody_dca_ik") => DCA_BOUNDS,
        Some("hypermedia.kinetics.sew_and_drape_garment") => GARMENT_BOUNDS,
        Some("hypermedia.geodesy.synthesize_ocean_spectrum") => WAVE_SPECTRUM_BOUNDS,
        Some("qualia.compute.compile_p64_surrogate_cartridge") => SURROGATE_BOUNDS,
        Some("qualia.biosphere.step_arthropod_gait_and_cuticle_emf") => ARTHROPOD_BOUNDS,
        Some("qualia.anatomy.admit_skl2_enthesis_and_lineage_weights") => SKL2_ENTHESES_BOUNDS,
        Some("hypermedia.manifold.weld_multibranch_sdf_collar_junction") => COLLAR_WELD_BOUNDS,
        Some("qualia.biosphere.grow_mycelium_anastomosis_and_bioluminescence") => MYCELIUM_BOUNDS,
        Some("qualia.biosphere.step_slime_mold_splash_cup_and_lichen") => SLIME_LICHEN_BOUNDS,
        Some("qualia.environment.evaluate_hydrometeor_icing_and_nakaya_snow") => HYDROMETEOR_BOUNDS,
        Some("qualia.environment.evaluate_orographic_wind_and_canopy_fsi") => WIND_FSI_BOUNDS,
        Some("qualia.environment.couple_hydro_capillary_intertidal_and_wakes") => HYDRO_CAPILLARY_BOUNDS,
        Some("qualia.environment.evaluate_atmo_electricity_aeolian_and_halos") => ATMO_ELECTRO_BOUNDS,
        Some("qualia.biosphere.step_pyro_botany_serotiny_and_pyrocumulus") => PYRO_BOTANY_BOUNDS,
        Some("qualia.biosphere.step_pedology_thixotropy_cracks_and_bioturbation") => PEDOLOGY_BOUNDS,
        Some("qualia.biosphere.step_fauna_cpg_respiration_lwir_and_magnetoreception") => FAUNA_CPG_BOUNDS,
        Some("qualia.biosphere.step_ecological_trampling_epizoochory_and_horizons") => ECO_HORIZONS_BOUNDS,
        Some("qualia.biosphere.compile_taxa_catalog_and_holosonic_sector") => TAXA_HOLOSONIC_BOUNDS,
        Some("qualia.provenance.compile_my_agents_10d_cbld_lineage") => MY_AGENTS_BOUNDS,
        Some("hypermedia.acoustics.decode_ogg_opus_and_aac") => OGG_OPUS_AAC_BOUNDS,
        Some("hypermedia.chronicle.decode_h264_avc_and_dnxhr") => H264_DNX_BOUNDS,
        Some("hypermedia.chronicle.mux_demux_mpegts_and_matroska_webm") => MPEGTS_MKV_BOUNDS,
        Some("hypermedia.chronicle.transcode_edl_fcpxml_otio_and_cea_captions") => TIMELINE_CEA_BOUNDS,
        Some("qualia.cooperative.consolidate_fiduciary_revrec_and_depreciation") => FIDUCIARY_REVREC_BOUNDS,
        Some("hypermedia.discourse.transcode_office_html_markdown_rtf_xlsx") => OFFICE_CODECS_BOUNDS,
        Some("hypermedia.surface.import_xcf_openraster_and_affinity") => XCF_ORA_BOUNDS,
        Some("hypermedia.locus.ingest_adsb_ais_filegdb_mif_and_mvt") => ADSB_AIS_MVT_BOUNDS,
        Some("hypermedia.discourse.process_pdf_acroform_xfdf_and_pades_sign") => PDF_ACROFORM_BOUNDS,
        Some("hypermedia.discourse.audit_bibliography_and_tex_review_proposals") => ACADEMIC_TEX_BOUNDS,
        Some("hypermedia.layout.animate_deck_morph_and_show_timeline") => DECK_MORPH_BOUNDS,
        Some("hypermedia.acoustics.render_pdc_daw_session_vbap_and_aiff") => PDC_DAW_BOUNDS,
        Some("hypermedia.electromagnetics.reconstruct_rf_csi_densepose_and_fall") => RF_CSI_BOUNDS,
        Some("hypermedia.radiance.distort_resample_and_quantize_32f") => DISTORT_32F_BOUNDS,
        Some("hypermedia.locus.recognize_gestures_and_shape_builder_planar") => SHAPE_BUILDER_BOUNDS,
        Some("hypermedia.radiance.render_vector_gpu_hybrid_and_profile") => VECTOR_GPU_PROFILE_BOUNDS,
        Some("hypermedia.acoustics.preview_bounded_pcm_and_pixel_surface") => STUDIO_PREVIEW_BOUNDS,
        Some("qualia.container.pack_and_verify_qap_package") => QAP_PACK_BOUNDS,
        Some("qualia.container.archive_and_prune_bitemporal_qar") => QAR_ARCHIVE_BOUNDS,
        Some("qualia.network.seal_and_verify_qnf_evidence_bundle") => QNF_BUNDLE_BOUNDS,
        Some("qualia.container.backup_and_restore_shamir_q42j") => SHAMIR_Q42J_BOUNDS,
        Some("qualia.interchange.compile_hcf_and_yaml_ld_q42") => HCF_YAML_BOUNDS,
        Some("qualia.vibe.validate_qudt_bounds_and_reversibility_sidecar") => ABI_AUDIT_BOUNDS,
        Some("qualia.crypto.encapsulate_xwing_mlkem768_and_sign_mldsa87") => XWING_QECP87_BOUNDS,
        Some("qualia.crypto.seal_anti_coercion_vault_v2") => VAULT_V2_BOUNDS,
        Some("qualia.crypto.evaluate_bfv_homomorphic_circuit") => BFV_CIRCUIT_BOUNDS,
        Some("qualia.governance.validate_triad_and_relational_directory") => TRIAD_DIRECTORY_BOUNDS,
        Some("qualia.economics.meter_five_orthogonal_usage_and_six_currencies") => METER_4242_BOUNDS,
        Some("qualia.cooperative.settle_five_rail_wallet_and_iso20022") => COOP_ISO20022_BOUNDS,
        Some("qualia.poet.project_thoughtware_galaxy_and_utf_lexicon") => POET_GALAXY_BOUNDS,
        Some("qualia.wellfair.model_maternal_fetal_dyad_and_birth_record") => WELLFAIR_DYAD_BOUNDS,
        Some("qualia.wellfair.compile_visible_human_17system_atlas_10d") => VISIBLE_HUMAN_BOUNDS,
        Some("qualia.vision.extract_consent_gated_rppg_evm_and_pad") => RPPG_EVM_PAD_BOUNDS,
        Some("qualia.governance.enforce_dom_ax1_intenteco_poiesis_dossier") => DOM_AX1_DOSSIER_BOUNDS,
        Some("qualia.compute.compile_p64_moe_and_deltanet_cartridge") => P64_MOE_BOUNDS,
        Some("hypermedia.layout.compile_aether_holo_glyph_and_hud_256") => AETHER_HUD_BOUNDS,
        Some("qualia.compute.orchestrate_colab_burst_quarantine_wave") => COLAB_WAVE_BOUNDS,
        Some("hypermedia.locus.import_svg_to_locus_and_gradient_tree") => SVG_IMPORT_BOUNDS,
        Some("hypermedia.manifold.decompile_10d_to_workspace_handles") => DECOMPILE_10D_BOUNDS,
        Some("hypermedia.geodesy.decompile_m64_to_heightfield_and_strata") => DECOMPILE_M64_BOUNDS,
        Some("hypermedia.electromagnetics.decompile_emf_to_field_and_dipoles") => DECOMPILE_EMF_BOUNDS,
        Some("hypermedia.acoustics.decode_qac_and_flac_to_multichannel") => DECODE_QAC_FLAC_BOUNDS,
        Some("qualia.container.unpack_hmc_and_apply_delta") => UNPACK_HMC_BOUNDS,
        Some("hypermedia.kinetics.import_lottie_and_retarget_vector") => LOTTIE_IMPORT_BOUNDS,
        Some("hypermedia.surface.decompile_materialx_and_openpbr") => MTLX_DECOMPILE_BOUNDS,
        Some("hypermedia.interchange.import_urdf_sdf_and_3mf") => URDF_3MF_BOUNDS,
        Some("hypermedia.manifold.import_ifc4x3_bim_to_10d") => IFC43_IMPORT_BOUNDS,
        Some("hypermedia.radiance.invert_lut_and_fit_color_profile") => INVERT_LUT_BOUNDS,
        Some("hypermedia.discourse.decompile_docx_pptx_and_pdf_tables") => DECOMPILE_DOCS_BOUNDS,
        Some("qualia.category.compute_10d_gtop_pushout_and_multiscale_kan") => KAN_GTOP_BOUNDS,
        Some("qualia.logic.saturate_relational_egraph_and_smt_theories") => EGRAPH_SMT_BOUNDS,
        Some("hypermedia.interchange.roundtrip_openusd_livrps_and_alembic") => OPENUSD_ABC_BOUNDS,
        Some("qualia.interchange.roundtrip_cgns_exodus_vtkhdf_sbml_and_edf") => SCI_FORMATS_BOUNDS,
        Some("hypermedia.interchange.roundtrip_gerber_x3_odb_ipc2581_and_ac_spice") => GERBER_SPICE_BOUNDS,
        Some("hypermedia.interchange.roundtrip_polyphonic_musicxml_mei_and_smufl") => MUSICXML_MEI_BOUNDS,
        Some("hypermedia.manifold.roundtrip_nurbs_step_ap242_pmi_brep") => NURBS_AP242_BOUNDS,
        Some("hypermedia.interchange.transcode_arrow_parquet_and_duckdb_cube") => ARROW_PARQUET_BOUNDS,
        Some("hypermedia.radiance.solve_full_prb_svbrdf_and_sdf_inverse") => PRB_SVBRDF_BOUNDS,
        Some("hypermedia.electromagnetics.solve_3d_avm_fdtd_topology_inverse") => AVM_FDTD_BOUNDS,
        Some("hypermedia.acoustics.separate_convolutive_ilrma_and_3d_rir_inverse") => ILRMA_RIR_BOUNDS,
        Some("hypermedia.kinetics.solve_3d_navier_stokes_and_contact_adjoint") => NS_CONTACT_BOUNDS,
        Some("hypermedia.geodesy.solve_3d_viscoelastic_fwi_tomography") => VISCO_FWI_BOUNDS,
        Some("hypermedia.kinetics.optimize_structural_simp_and_eigenmode_adjoint") => SIMP_EIGEN_BOUNDS,
        Some("hypermedia.acoustics.invert_synthesizer_patch_and_articulatory_tract") => TRACT_PATCH_BOUNDS,
        Some("hypermedia.manifold.invert_procedural_grammar_and_allometry") => GRAMMAR_ALLOM_BOUNDS,
        Some("hypermedia.fabrication.reconstruct_5axis_cnc_and_dexel_swept_volume") => CNC_DEXEL_BOUNDS,
        Some("qualia.chemistry.fit_ab_initio_forcefield_and_reaction_kinetics") => FORCEFIELD_KINETICS_BOUNDS,
        Some("hypermedia.kinetics.invert_motion_capture_to_pga_dynamics") => RNEA_MOCAP_BOUNDS,
        Some("hypermedia.surface.inverse_cook_material_graph_params") => INV_MATGRAPH_BOUNDS,
        Some("qualia.physics.solve_3d_boltzmann_sn_mc_and_cram_bateman") => BOLTZMANN_CRAM_BOUNDS,
        Some("hypermedia.electromagnetics.solve_3d3v_relativistic_pic_and_mhd") => PIC_MHD_BOUNDS,
        Some("qualia.quantum.solve_3d_ab_initio_molecular_and_periodic_dft") => DFT_3D_BOUNDS,
        Some("qualia.chemistry.step_all_atom_reactive_md_and_pme") => MD_PME_BOUNDS,
        Some("qualia.medical.reconstruct_clinical_dicom_mri_pet_ultrasound") => CLINICAL_RECON_BOUNDS,
        Some("qualia.neuro.solve_branched_hines_connectome_and_ephaptics") => HINES_NEURO_BOUNDS,
        Some("qualia.bio.solve_whole_body_pbpk_ddi_and_organ_perfusion") => WBPBPK_BOUNDS,
        Some("qualia.biology.fold_coarse_grained_biopolymer_and_morphoelastic_tissue") => MORPHO_BIO_BOUNDS,
        Some("qualia.bio.simulate_chemotactic_wound_repair_and_metapopulation_seir") => WOUND_SEIR_BOUNDS,
        Some("qualia.anatomy.simulate_anatomical_resection_and_cosserat_suture") => RESECTION_SUTURE_BOUNDS,
        Some("hypermedia.fabrication.simulate_3d_moldflow_cross_wlf_and_composite_drape") => MOLDFLOW_CFRP_BOUNDS,
        Some("hypermedia.fabrication.plan_5axis_cnc_trochoidal_and_collision_cam") => CAM_5AXIS_BOUNDS,
        Some("hypermedia.geodesy.solve_3d_full_stokes_glaciology_and_seismogenic_rupture") => GLACIOLOGY_OKADA_BOUNDS,
        Some("hypermedia.infrastructure.solve_network_traffic_epanet_gga_and_moc_surge") => TRAFFIC_EPANET_BOUNDS,
        Some("qualia.accessibility.transcribe_ueb_nemeth_braille_and_bt1702_hdr") => UEB_BT1702_BOUNDS,
        Some("hypermedia.chronicle.solve_sfm_slam_camera_matchmove") => SFM_SLAM_BOUNDS,
        Some("hypermedia.radiance.key_chroma_spill_and_deep_exr_merge") => CHROMA_DEEP_EXR_BOUNDS,
        Some("hypermedia.radiance.inpaint_patchmatch_and_poisson_seamless_clone") => PATCHMATCH_POISSON_BOUNDS,
        Some("hypermedia.radiance.retouch_frequency_separation_and_liquify_cage") => FREQSEP_LIQUIFY_BOUNDS,
        Some("hypermedia.chronicle.interpolate_optical_flow_frames_and_deflicker") => OPTFLOW_DEFLICKER_BOUNDS,
        Some("hypermedia.manifold.train_and_prune_3dgs_2dgs_radiance_splats") => SPLATS_3DGS_BOUNDS,
        Some("hypermedia.radiance.denoise_oidn_svgf_aov_guided") => SVGF_DENOISE_BOUNDS,
        Some("hypermedia.manifold.remesh_intrinsic_quad_field_and_boolean_sdf_csg") => QUAD_CSG_BOUNDS,
        Some("hypermedia.kinetics.solve_dual_quaternion_cage_and_jiggle_secondary") => DQS_JIGGLE_BOUNDS,
        Some("hypermedia.kinetics.retarget_viseme_lip_sync_and_facial_facs") => VISEME_FACS_BOUNDS,
        Some("hypermedia.kinetics.fracture_clustered_rbd_and_constraint_glue") => RBD_GLUE_BOUNDS,
        Some("hypermedia.acoustics.synthesize_physical_modal_waveguide_and_granular") => MODAL_GRANULAR_BOUNDS,
        Some("hypermedia.acoustics.binauralize_personalized_sofa_hrtf_and_dolby_adm") => SOFA_ADM_BOUNDS,
        Some("hypermedia.glyph.compile_variable_opentype_and_colrv1_font") => OPENTYPE_COLRV1_BOUNDS,
        Some("hypermedia.discourse.compile_epub3_accessible_media_overlay") => EPUB3_SMIL_BOUNDS,
        Some("hypermedia.live.compile_openxr_hand_eye_foveated_session") => OPENXR_FOVEA_BOUNDS,
        Some("qualia.physics.solve_combustion_reacting_navier_stokes_soot") => COMBUSTION_SOOT_BOUNDS,
        Some("qualia.physics.solve_non_newtonian_viscoelastic_foam_and_phase_field") => VISCOELASTIC_CH_BOUNDS,
        Some("qualia.cosmos.solve_stellar_radiative_transfer_and_kerr_geodesics") => KERR_GRRT_BOUNDS,
        Some("qualia.quantum.solve_open_quantum_lindblad_and_tensor_network_mps") => LINDBLAD_MPS_BOUNDS,
        Some("qualia.linguistics.align_phonological_ipa_prosody_and_first_nations_lexicon") => IPA_TKBC_BOUNDS,
        Some("hypermedia.cosmos.transform_relativistic_barycentric_proper_time_frames") => REL_FRAMES_BOUNDS,
        Some("hypermedia.cosmos.compute_cr3bp_lagrange_halo_and_invariant_manifolds") => CR3BP_BOUNDS,
        Some("qualia.relativity.reconcile_minkowski_lightcone_causal_nquin_forks") => MINKOWSKI_BOUNDS,
        Some("qualia.relativity.transform_observer_worldline_aberration_and_doppler_emf") => ABERRATION_EMF_BOUNDS,
        Some("qualia.network.encode_ccsds_bp7_custody_and_ca_polar_deep_space_link") => CCSDS_BP7_BOUNDS,
        Some("hypermedia.geodesy.transform_iau_selenographic_areographic_and_polyhedral_gravity") => IAU_GEODESY_BOUNDS,
        Some("hypermedia.geodesy.invert_planetary_subsurface_gpr_and_polar_volatiles") => GPR_VOLATILES_BOUNDS,
        Some("qualia.environment.solve_closed_loop_eclss_mass_thermal_and_shielding_twin") => ECLSS_TWIN_BOUNDS,
        Some("hypermedia.electromagnetics.pack_8component_em_tensor_and_antenna_link_pattern") => EM8_LINK_BOUNDS,
        Some("hypermedia.electromagnetics.compute_4d_5d_plenoptic_lightfield_and_slm_cgh_hologram") => SLM_CGH_BOUNDS,
        Some("hypermedia.radiance.fit_and_tabulate_measured_bsdf_bssrdf_and_spd") => BSDF_SPD_BOUNDS,
        Some("hypermedia.acoustics.focus_ultrasonic_phased_array_midair_haptics_qac") => ULTRASONIC_HAPTIC_BOUNDS,
        Some("hypermedia.acoustics.synthesize_vibrotactile_tribology_and_seismic_infrasound_qac") => TRIBOLOGY_INFRA_BOUNDS,
        Some("qualia.chemosensory.identify_gcms_lcms_fragmentation_and_retention_spectra") => GCMS_KOVATS_BOUNDS,
        Some("qualia.chemosensory.advect_turbulent_voc_odor_plume_and_hazard_dispersion") => VOC_PLUME_BOUNDS,
        Some("qualia.chemosensory.predict_olfactory_gustatory_gpcr_receptor_affinity_matrix") => GPCR_CHEMO_BOUNDS,
        Some("qualia.quantum.compute_electronic_band_structure_and_phonon_dispersion") => BANDS_PHONON_BOUNDS,
        Some("qualia.matter.compile_endf6_nuclear_cross_sections_and_constitutive_m64") => ENDF6_M64_BOUNDS,
        Some("hypermedia.fabrication.slice_functionally_graded_voxel_alloy_and_isru_regolith") => FGM_ISRU_BOUNDS,
        Some("hypermedia.fabrication.author_and_verify_gdsii_oasis_lithography_drc_lvs_opc") => GDSII_OPC_BOUNDS,
        Some("hypermedia.infrastructure.solve_dc48v_solar_mppt_microgrid_and_droop_bus") => DC48V_MPPT_BOUNDS,
        Some("qualia.matter.estimate_battery_soh_eis_and_kalman_remaining_useful_life") => BATTERY_EIS_BOUNDS,
        Some("qualia.matter.synthesize_pinch_heat_exchanger_network_and_thermal_bus") => PINCH_HEX_BOUNDS,
        Some("qualia.materials.certify_nondestructive_weld_casting_porosity_and_residual_stress") => NDT_NIYAMA_BOUNDS,
        Some("qualia.genomics.profile_bisulfite_methylation_atac_chromatin_and_epigenetic_age") => EPIGENOMICS_BOUNDS,
        Some("qualia.medical.decompose_multilead_hd_emg_eeg_ecg_motor_units") => HD_EMG_BOUNDS,
        Some("qualia.anatomy.calibrate_personalized_musculoskeletal_twin_from_emg_and_kinematics") => MSK_CAL_BOUNDS,
        Some("qualia.biosphere.couple_watershed_ecohydrology_l_system_phenology_and_edna") => WATERSHED_EDNA_BOUNDS,
        Some("qualia.privacy.seal_revocable_zk_biometric_fuzzy_extractor_anchor") => ZK_BIO_ANCHOR_BOUNDS,
        Some("qualia.privacy.audit_biometric_shacl_anti_surveillance_invariants") => ANTI_SURV_SHACL_BOUNDS,
        Some("qualia.genomics.curate_indigenous_biocultural_genomic_data_custody") => BC_GENOMICS_BOUNDS,
        Some("qualia.bio.model_spaceflight_microgravity_bone_fluid_and_radiation_physiology") => SPACEFLIGHT_BIO_BOUNDS,
        Some("qualia.governance.compile_rdfs_shacl_shex_and_n3logic_statute_graph") => STATUTE_Q42_BOUNDS,
        Some("qualia.governance.enforce_contextual_discoverability_adversary_block_and_guardianship") => FIDUCIARY_GUARD_BOUNDS,
        Some("qualia.rights.issue_and_verify_pq_enumerated_identifier_and_title_proofs") => PQ_VC_BOUNDS,
        Some("qualia.rights.step_commercial_recoupment_to_permissive_commons_state_machine") => RECOUPMENT_SM_BOUNDS,
        Some("qualia.provenance.compile_transitive_sbom_hbom_and_supply_custody_tree") => SBOM_HBOM_BOUNDS,
        Some("qualia.linguistics.align_non_anglocentric_cross_mother_tongue_concept_graph") => POLYCENTRIC_LEX_BOUNDS,
        Some("qualia.linguistics.curate_oral_history_prosodic_archive_with_tk_bc_boundaries") => ORAL_HISTORY_BOUNDS,
        Some("qualia.governance.simulate_treaty_commons_resource_quota_and_dispute_escrow") => TREATY_ESCROW_BOUNDS,
        Some("qualia.vibe.step_deterministic_pulse_comm_and_aura_state_automaton") => PULSE_AURA_BOUNDS,
        Some("qualia.ai.step_neuromorphic_snn_lif_izhikevich_p64_topology") => SNN_P64_BOUNDS,
        Some("qualia.ai.bridge_neurosymbolic_latent_to_verified_q42_nquin_grounding") => NEUROSYM_Q42_BOUNDS,
        Some("qualia.anvil.synthesize_and_verify_fpga_rtl_bitstream_and_wcet") => ANVIL_FPGA_BOUNDS,
        Some("qualia.anvil.compile_openqasm3_pulse_and_route_heterogeneous_npu_dsp_qpu") => ANVIL_QASM3_BOUNDS,
        Some("qualia.storage.encode_decode_synthetic_dna_quaternary_fountain_archive") => DNA_FOUNTAIN_BOUNDS,
        Some("qualia.storage.layout_5d_femtosecond_fused_silica_quartz_and_rosetta_microetch") => QUARTZ_5D_BOUNDS,
        Some("qualia.storage.verify_zero_dependency_millennial_bootstrap_decoder_chain") => MILLENNIAL_BOOT_BOUNDS,
        Some("qualia.openworld.rebase_floating_origin_ecef_enu") => VOL3_P13_629_BOUNDS,
        Some("qualia.openworld.build_spherical_clipmap_lod_rings") => VOL3_P13_630_BOUNDS,
        Some("qualia.openworld.stream_predictive_world_cells_hmc") => VOL3_P13_631_BOUNDS,
        Some("qualia.openworld.partition_aoi_interest_and_priority_sync") => VOL3_P13_632_BOUNDS,
        Some("qualia.openworld.handoff_seamless_zone_authority_lease") => VOL3_P13_633_BOUNDS,
        Some("qualia.openworld.reconcile_client_prediction_pga_dead_reckoning") => VOL3_P13_634_BOUNDS,
        Some("qualia.openworld.merge_persistent_world_crdt_deltas") => VOL3_P13_635_BOUNDS,
        Some("qualia.openworld.witness_deterministic_physics_anticheat") => VOL3_P13_636_BOUNDS,
        Some("qualia.openworld.route_diegetic_spatial_voice_hoa_opus") => VOL3_P13_637_BOUNDS,
        Some("qualia.openworld.enforce_parcel_sanctuary_commons_boundary") => VOL3_P13_638_BOUNDS,
        Some("qualia.openworld.hydrate_dehydrate_offscreen_aliveness") => VOL3_P13_639_BOUNDS,
        Some("qualia.openworld.carve_spline_roads_rivers_bridges_tunnels") => VOL3_P13_640_BOUNDS,
        Some("qualia.openworld.compose_enterable_interior_exterior_portals") => VOL3_P13_641_BOUNDS,
        Some("qualia.openworld.accumulate_dynamic_weather_surface_states") => VOL3_P13_642_BOUNDS,
        Some("qualia.openworld.orchestrate_emergent_world_event_director") => VOL3_P13_643_BOUNDS,
        Some("qualia.openworld.project_diegetic_wayfinding_and_cartography") => VOL3_P13_644_BOUNDS,
        Some("hypermedia.geodesy.transform_crs_datum_and_geoid_undulation") => VOL3_P13_645_BOUNDS,
        Some("hypermedia.geodesy.fuse_multires_lidar_dem_and_bathymetry") => VOL3_P13_646_BOUNDS,
        Some("hypermedia.geodesy.compute_multiscale_geomorphometry_landforms") => VOL3_P13_647_BOUNDS,
        Some("hypermedia.geodesy.solve_gravity_anomaly_and_magnetic_igrf") => VOL3_P13_648_BOUNDS,
        Some("hypermedia.geodesy.evolve_alluvial_meander_and_coastal_cliff") => VOL3_P13_649_BOUNDS,
        Some("hypermedia.geodesy.synthesize_procedural_tectonic_continent") => VOL3_P13_650_BOUNDS,
        Some("qualia.geospatial.ingest_stac_cog_netcdf_zarr_datacube") => VOL3_P13_651_BOUNDS,
        Some("qualia.geospatial.build_pmtiles_mvt_vector_pyramid") => VOL3_P13_652_BOUNDS,
        Some("qualia.geospatial.compute_viewshed_solar_horizon_and_fresnel") => VOL3_P13_653_BOUNDS,
        Some("qualia.geospatial.delineate_watershed_strahler_and_flood_inundation") => VOL3_P13_654_BOUNDS,
        Some("qualia.geospatial.solve_circuitscape_habitat_and_least_cost_corridor") => VOL3_P13_655_BOUNDS,
        Some("qualia.geospatial.map_match_gps_trajectories_and_spacetime_prism") => VOL3_P13_656_BOUNDS,
        Some("hypermedia.cosmos.integrate_symplectic_nbody_and_spice_ephemeris") => VOL3_P13_657_BOUNDS,
        Some("hypermedia.cosmos.synthesize_cratered_airless_regolith_and_exosphere") => VOL3_P13_658_BOUNDS,
        Some("hypermedia.cosmos.step_magnetosphere_bowshock_and_aurora_oval") => VOL3_P13_659_BOUNDS,
        Some("hypermedia.cosmos.model_exoplanet_transit_rv_and_transmission_spectrum") => VOL3_P13_660_BOUNDS,
        Some("hypermedia.cosmos.project_gaia_hipparcos_starfield_and_constellations") => VOL3_P13_661_BOUNDS,
        Some("hypermedia.cosmos.solve_orbital_attitude_reaction_wheels_and_thermal") => VOL3_P13_662_BOUNDS,
        Some("qualia.environment.solve_catchment_richards_vadose_and_groundwater") => VOL3_P13_663_BOUNDS,
        Some("qualia.environment.simulate_wildland_urban_ember_spotfire_and_smoke") => VOL3_P13_664_BOUNDS,
        Some("qualia.environment.solve_coastal_swan_waves_rip_currents_and_sediment") => VOL3_P13_665_BOUNDS,
        Some("qualia.environment.evaluate_urban_canyon_mrt_and_utci_comfort") => VOL3_P13_666_BOUNDS,
        Some("qualia.environment.step_century_soil_carbon_nitrogen_phosphorus") => VOL3_P13_667_BOUNDS,
        Some("qualia.environment.model_light_skyglow_and_noise_pollution_sheds") => VOL3_P13_668_BOUNDS,
        Some("qualia.infrastructure.solve_ac_dc_optimal_power_flow_and_grid_stability") => VOL3_P13_669_BOUNDS,
        Some("hypermedia.infrastructure.assign_multimodal_equilibrium_transit_network") => VOL3_P13_670_BOUNDS,
        Some("hypermedia.infrastructure.solve_district_heating_cooling_and_sewer_swmm") => VOL3_P13_671_BOUNDS,
        Some("qualia.infrastructure.monitor_bridge_dam_structural_health_twin") => VOL3_P13_672_BOUNDS,
        Some("qualia.infrastructure.plan_fiber_5g_lora_mesh_coverage") => VOL3_P13_673_BOUNDS,
        Some("qualia.infrastructure.optimize_circular_material_waste_and_fleet_vrp") => VOL3_P13_674_BOUNDS,
        Some("qualia.oceanography.step_baroclinic_ocean_circulation_and_upwelling") => VOL3_P13_675_BOUNDS,
        Some("qualia.oceanography.synthesize_directional_jonswap_swell_and_rogue_waves") => VOL3_P13_676_BOUNDS,
        Some("qualia.oceanography.solve_marine_carbonate_aragonite_and_npzd") => VOL3_P13_677_BOUNDS,
        Some("qualia.oceanography.propagate_acoustic_sofar_and_tsunami_shallow_water") => VOL3_P13_678_BOUNDS,
        Some("qualia.meteorology.step_mesoscale_compressible_weather_fronts") => VOL3_P13_679_BOUNDS,
        Some("qualia.meteorology.step_two_moment_cloud_microphysics_and_lightning") => VOL3_P13_680_BOUNDS,
        Some("qualia.meteorology.render_volumetric_cloudscape_and_weather_radar") => VOL3_P13_681_BOUNDS,
        Some("qualia.meteorology.generate_stochastic_weather_year_epw") => VOL3_P13_682_BOUNDS,
        Some("qualia.geology.build_implicit_3d_stratigraphic_fault_fold_model") => VOL3_P13_683_BOUNDS,
        Some("qualia.geology.grow_karst_cave_conduits_and_speleothems") => VOL3_P13_684_BOUNDS,
        Some("qualia.geology.simulate_lahar_debris_flow_and_ash_tephra") => VOL3_P13_685_BOUNDS,
        Some("qualia.geology.classify_petrology_mineral_assemblage_and_ore_grade") => VOL3_P13_686_BOUNDS,
        Some("qualia.urbanism.subdivide_cadastral_parcels_and_street_blocks") => VOL3_P13_687_BOUNDS,
        Some("qualia.urbanism.solve_solar_setback_envelope_and_form_code") => VOL3_P13_688_BOUNDS,
        Some("qualia.urbanism.analyze_space_syntax_isovist_and_walkability") => VOL3_P13_689_BOUNDS,
        Some("qualia.urbanism.simulate_disaster_evacuation_and_shelter_siting") => VOL3_P13_690_BOUNDS,
        Some("qualia.biology.predict_multimer_backbone_and_idr_ensemble") => VOL3_P14_691_BOUNDS,
        Some("qualia.biology.dock_flexible_ligand_pocket_and_alchemical_fep") => VOL3_P14_692_BOUNDS,
        Some("qualia.biology.solve_allosteric_enzyme_kinetics_and_transporters") => VOL3_P14_693_BOUNDS,
        Some("qualia.biology.simulate_subcellular_organelle_trafficking_and_cytoskeleton") => VOL3_P14_694_BOUNDS,
        Some("qualia.biology.step_mitotic_meiotic_cell_cycle_and_spindle_mechanics") => VOL3_P14_695_BOUNDS,
        Some("qualia.biology.evaluate_autophagy_senescence_and_apoptosis_fate") => VOL3_P14_696_BOUNDS,
        Some("qualia.genomics.align_reads_to_variation_pangenome_graph") => VOL3_P14_697_BOUNDS,
        Some("qualia.genomics.call_phased_variants_and_structural_rearrangements") => VOL3_P14_698_BOUNDS,
        Some("qualia.genomics.infer_single_cell_spatial_transcriptomics_velocity") => VOL3_P14_699_BOUNDS,
        Some("qualia.genomics.reconstruct_3d_chromatin_hic_tad_and_epigenome") => VOL3_P14_700_BOUNDS,
        Some("qualia.genomics.solve_genome_scale_metabolic_dfba_and_isotope_mfa") => VOL3_P14_701_BOUNDS,
        Some("qualia.genomics.design_and_audit_crispr_prime_guide_specificity") => VOL3_P14_702_BOUNDS,
        Some("qualia.bio.couple_mechanotransduction_yap_taz_and_ecm_remodeling") => VOL3_P14_703_BOUNDS,
        Some("qualia.bio.grow_sprouting_angiogenesis_and_microvascular_perfusion") => VOL3_P14_704_BOUNDS,
        Some("qualia.bio.simulate_stem_cell_niche_and_organoid_lumenogenesis") => VOL3_P14_705_BOUNDS,
        Some("qualia.bio.evolve_germinal_center_affinity_maturation_and_repertoire") => VOL3_P14_706_BOUNDS,
        Some("qualia.bio.step_within_host_viral_bacterial_pkpd_dynamics") => VOL3_P14_707_BOUNDS,
        Some("qualia.bio.entrain_multioscillator_circadian_and_endocrine_clocks") => VOL3_P14_708_BOUNDS,
        Some("qualia.anatomy.solve_1d_3d_cardiovascular_hemodynamics_and_valves") => VOL3_P14_709_BOUNDS,
        Some("qualia.anatomy.solve_weibel_bronchial_airflow_and_vq_gas_exchange") => VOL3_P14_710_BOUNDS,
        Some("qualia.anatomy.solve_pennate_hill_muscle_fascia_and_joint_contact") => VOL3_P14_711_BOUNDS,
        Some("qualia.anatomy.step_gastrointestinal_motility_digestion_and_enterohepatic") => VOL3_P14_712_BOUNDS,
        Some("qualia.anatomy.solve_nephron_glomerular_tubular_and_acid_base_balance") => VOL3_P14_713_BOUNDS,
        Some("qualia.anatomy.couple_endocrine_hpa_hpt_pancreatic_homeostasis") => VOL3_P14_714_BOUNDS,
        Some("qualia.anatomy.solve_stolwijk_fiala_multinode_thermoregulation") => VOL3_P14_715_BOUNDS,
        Some("qualia.neuro.step_thalamocortical_basal_ganglia_cerebellar_loops") => VOL3_P14_716_BOUNDS,
        Some("qualia.neuro.transduce_retinal_photoreceptor_and_early_vision") => VOL3_P14_717_BOUNDS,
        Some("qualia.neuro.transduce_cochlear_outer_hair_cell_and_auditory_nerve") => VOL3_P14_718_BOUNDS,
        Some("qualia.neuro.transduce_vestibular_otolith_and_proprioceptive_spindles") => VOL3_P14_719_BOUNDS,
        Some("qualia.neuro.couple_astrocyte_tripartite_neurovascular_and_glymphatic") => VOL3_P14_720_BOUNDS,
        Some("qualia.neuro.modulate_dopamine_serotonin_ach_ne_plasticity") => VOL3_P14_721_BOUNDS,
        Some("qualia.botany.solve_farquhar_c3_c4_cam_and_stomatal_optimality") => VOL3_P14_722_BOUNDS,
        Some("qualia.botany.couple_cohesion_tension_xylem_and_munch_phloem_flow") => VOL3_P14_723_BOUNDS,
        Some("qualia.botany.grow_3d_root_architecture_hydrotropism_and_exudates") => VOL3_P14_724_BOUNDS,
        Some("qualia.botany.step_photoperiod_vernalization_florigen_and_fruiting") => VOL3_P14_725_BOUNDS,
        Some("qualia.botany.grow_vascular_cambium_wood_rings_and_reaction_wood") => VOL3_P14_726_BOUNDS,
        Some("qualia.botany.simulate_seed_aerodynamics_hydrochory_and_dormancy_bank") => VOL3_P14_727_BOUNDS,
        Some("qualia.zoology.compile_comparative_bauplan_and_ontogenetic_allometry") => VOL3_P14_728_BOUNDS,
        Some("qualia.zoology.step_kooijman_dynamic_energy_budget_life_history") => VOL3_P14_729_BOUNDS,
        Some("qualia.zoology.solve_comparative_aquatic_aerial_arboreal_fossorial_locomotion") => VOL3_P14_730_BOUNDS,
        Some("qualia.zoology.project_species_sensory_umwelt_and_perceptual_world") => VOL3_P14_731_BOUNDS,
        Some("qualia.zoology.simulate_foraging_territoriality_home_range_and_migration") => VOL3_P14_732_BOUNDS,
        Some("qualia.zoology.synthesize_syrinx_larynx_stridulation_and_bioluminescence") => VOL3_P14_733_BOUNDS,
        Some("qualia.microbiology.grow_multispecies_biofilm_eps_and_quorum_sensing") => VOL3_P14_734_BOUNDS,
        Some("qualia.microbiology.solve_microbiome_community_dfba_and_syntrophy") => VOL3_P14_735_BOUNDS,
        Some("qualia.microbiology.step_bacteriophage_lytic_lysogenic_crispr_dynamics") => VOL3_P14_736_BOUNDS,
        Some("qualia.microbiology.couple_mycorrhizal_rhizobial_nutrient_carbon_trade") => VOL3_P14_737_BOUNDS,
        Some("qualia.microbiology.evaluate_chemolithoautotrophic_redox_tower_energetics") => VOL3_P14_738_BOUNDS,
        Some("qualia.biosphere.step_allometric_trophic_web_and_keystone_cascades") => VOL3_P14_739_BOUNDS,
        Some("qualia.biosphere.solve_pollination_dispersal_mutualistic_phenology") => VOL3_P14_740_BOUNDS,
        Some("qualia.biosphere.analyze_metacommunity_pva_and_genetic_rescue") => VOL3_P14_741_BOUNDS,
        Some("qualia.biosphere.step_forest_gap_succession_and_biome_biogeography") => VOL3_P14_742_BOUNDS,
        Some("qualia.biosphere.compute_ecoacoustic_soundscape_indices_and_guild_occupancy") => VOL3_P14_743_BOUNDS,
        Some("qualia.twin.map_gibsonian_affordance_surface_for_morphology") => VOL3_P14_744_BOUNDS,
        Some("qualia.twin.step_autonomous_ethogram_needs_memory_and_social_bonds") => VOL3_P14_745_BOUNDS,
        Some("qualia.twin.ground_twin_state_from_sparse_field_telemetry") => VOL3_P14_746_BOUNDS,
        Some("qualia.twin.project_multi_standpoint_epistemic_twin_views") => VOL3_P14_747_BOUNDS,
        Some("qualia.medical.solve_12lead_ecg_and_noninvasive_ecgi_inverse") => VOL3_P14_748_BOUNDS,
        Some("qualia.medical.analyze_pulsatile_doppler_and_shearwave_elastography") => VOL3_P14_749_BOUNDS,
        Some("qualia.medical.optimize_pharmacogenomic_bayesian_therapeutic_dosing") => VOL3_P14_750_BOUNDS,
        Some("qualia.medical.design_custom_prosthetic_socket_and_orthotic_lattice") => VOL3_P14_751_BOUNDS,
        Some("qualia.medical.optimize_imrt_proton_fluence_and_ntcp_tcp_plan") => VOL3_P14_752_BOUNDS,
        Some("qualia.wellfair.evaluate_longitudinal_personal_health_baseline_sanctuary") => VOL3_P14_753_BOUNDS,
        Some("qualia.wellfair.orchestrate_fiduciary_care_circle_and_supported_decision") => VOL3_P14_754_BOUNDS,
        Some("qualia.wellfair.track_pediatric_developmental_growth_and_immunization") => VOL3_P14_755_BOUNDS,
        Some("qualia.wellfare.reconcile_polypharmacy_anticholinergic_and_treatment_burden") => VOL3_P14_756_BOUNDS,
        Some("qualia.wellfare.plan_icf_functional_rehabilitation_and_home_adaptation") => VOL3_P14_757_BOUNDS,
        Some("qualia.wellfare.match_zero_knowledge_community_support_entitlements") => VOL3_P14_758_BOUNDS,
        Some("qualia.agronomy.simulate_syntropic_agroforestry_and_crop_rotation") => VOL3_P14_759_BOUNDS,
        Some("qualia.agronomy.model_integrated_pest_beneficial_predator_dynamics") => VOL3_P14_760_BOUNDS,
        Some("qualia.evolution.infer_dated_phylogeny_and_ancestral_character_states") => VOL3_P14_761_BOUNDS,
        Some("qualia.evolution.reconstruct_procrustes_morphospace_and_fossil_retrodeformation") => VOL3_P14_762_BOUNDS,
        Some("qualia.ergonomics.audit_rula_reba_niosh_cumulative_biomechanical_load") => VOL3_P14_763_BOUNDS,
        Some("qualia.ergonomics.compute_reach_visibility_clearance_and_wearable_fit") => VOL3_P14_764_BOUNDS,
        Some("hypermedia.chronicle.capture_deterministic_movie") => FPS_BOUNDS,
        Some("hypermedia.discourse.inspect_engine_telemetry") => TARGET_FPS_BOUNDS,
        Some("hypermedia.discourse.query_anatomical_ontology_pin") => ANATOMY_RAY_BOUNDS,
        Some("hypermedia.manifold.sweep_assembly_profile") => SWEEP_PROFILE_BOUNDS,
        Some("hypermedia.surface.bake_pbr_materialx") => PBR_BAKE_BOUNDS,
        Some("hypermedia.kinetics.step_simulation_zone") => SIM_ZONE_BOUNDS,
        Some("hypermedia.geodesy.advect_m64_grid") => ADVECT_M64_BOUNDS,
        Some("hypermedia.geodesy.couple_continuum_xpbd") => TERRAMECHANICS_BOUNDS,
        Some("hypermedia.locus.fillet") => FILLET_BOUNDS,
        Some("hypermedia.locus.resample") => RESAMPLE_LOCUS_BOUNDS,
        Some("hypermedia.locus.trim") => TRIM_LOCUS_BOUNDS,
        Some("hypermedia.manifold.bevel") => BEVEL_BOUNDS,
        Some("hypermedia.manifold.inset") => INSET_BOUNDS,
        Some("hypermedia.manifold.solidify") => SOLIDIFY_BOUNDS,
        Some("hypermedia.manifold.subdivide_catmull_clark") => SUBDIV_BOUNDS,
        Some("hypermedia.kinetics.solve_continuum_fem_lbm") => FEM_LBM_BOUNDS,
        Some("hypermedia.kinetics.drape_orthotropic_garment") => DRAPE_BOUNDS,
        Some("hypermedia.kinetics.simulate_causal_block_diagram") => BLOCK_SIM_BOUNDS,
        Some("hypermedia.kinetics.schedule_cpm_evm_montecarlo") => CPM_BOUNDS,
        Some("hypermedia.acoustics.analyze_ebu_r128_camelot_daw") => EBU_DAW_BOUNDS,
        Some("hypermedia.electromagnetics.sense_wifi_csi_vitals_aoa") => WIFI_CSI_BOUNDS,
        Some("hypermedia.manifold.calibrate_biological_subject") => BIO_CALIBRATE_BOUNDS,
        Some("hypermedia.kinetics.evaluate_mobility_fracture_risk") => FRACTURE_RISK_BOUNDS,
        Some("hypermedia.radiance.pack_sprite_sheet") => SPRITE_SHEET_BOUNDS,
        Some("hypermedia.radiance.develop_camera_raw_hdr") => RAW_HDR_BOUNDS,
        Some("hypermedia.radiance.grade_cdl_scopes") => CDL_GRADE_BOUNDS,
        Some("hypermedia.layout.solve_flexbox_grid_constraints") => FLEX_GRID_BOUNDS,
        Some("hypermedia.electromagnetics.raymarch_vox0_dda") => VOX0_BOUNDS,
        Some("hypermedia.electromagnetics.project_metamer_nullspace") => METAMER_BOUNDS,
        Some("hypermedia.locus.solve_parametric_sketch") => SKETCH_BOUNDS,
        Some("hypermedia.surface.expand_procedural_brush") => BRUSH_EXPAND_BOUNDS,
        Some("hypermedia.layout.synchronize_companion_frustum") => FRUSTUM_SYNC_BOUNDS,
        Some("hypermedia.layout.project_diegetic_surface") => DIEGETIC_BOUNDS,
        Some("hypermedia.layout.typeset_paged_foliation") => PAGED_FOLIATION_BOUNDS,
        Some(other) => qudt_bounds_vol2_vol3::lookup_vol2_vol3_vol4_bounds(other),
        None => &[],
    }
}

fn effect_names(effects: EffectSet) -> String {
    if effects.is_pure() {
        return "PURE_COMPUTE".into();
    }

    let known_effects = [
        (EffectSet::GRAPH_READ, "GRAPH_READ"),
        (EffectSet::GRAPH_MUTATE, "GRAPH_MUTATE"),
        (EffectSet::HARDWARE_IO, "HARDWARE_IO"),
        (EffectSet::EXTERNAL_NET, "EXTERNAL_NET"),
        (EffectSet::CRYPTO_VAULT, "CRYPTO_VAULT"),
        (EffectSet::TASK_SPAWN, "TASK_SPAWN"),
    ];
    let mut names = Vec::new();
    let mut remaining = effects.0;
    for (flag, name) in known_effects {
        if effects.contains_all(flag) {
            names.push(name.into());
            remaining &= !flag.0;
        }
    }
    if remaining != 0 {
        names.push(format!("{remaining:#010x}"));
    }
    names.join(" | ")
}

fn hex_bytes(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        let _ = write!(&mut s, "{b:02x}");
    }
    s
}

/// Serializes the category-theoretic ontology taxonomy for agentic discovery (`synth.ontology.categories`).
pub fn categories_json() -> Value {
    json!({
        "schema": "hypermedia.categorical-ontology/v1",
        "provider_iri": HYPERMEDIA_PROVIDER_DESCRIPTOR.canonical_iri.iri,
        "provider_alias": HYPERMEDIA_PROVIDER_DESCRIPTOR.short_alias,
        "naming_paradigm": "category-theoretic (Objects + Morphisms f: Domain -> Codomain; zero -craft/legacy product names)",
        "total_ontology_nquins": ONTOLOGY_NQUINS.len(),
        "categories": CATEGORIES.iter().map(|c| {
            let count = MORPHISMS.iter().filter(|m| m.category == c.id).count();
            json!({
                "id": c.id,
                "sub_namespace_id": c.sub_id,
                "iri": c.iri,
                "object_space": c.object_space,
                "morphism_purpose": c.pubmorphism_purpose,
                "replaces_legacy_terms": c.replaces_legacy_terms,
                "admitted_morphism_count": count,
            })
        }).collect::<Vec<_>>(),
    })
}

/// Serializes a single `AgenticMorphismSpec` including its `OntologicalContract` and `NQuin48` parity hashes.
pub fn morphism_to_json(m: &AgenticMorphismSpec) -> Value {
    let f = &m.abi_descriptor;
    let c = &f.contract;
    let pre_q = &ONTOLOGY_NQUINS[c.precondition_quin_span.0 as usize];
    let post_q = &ONTOLOGY_NQUINS[c.postcondition_quin_span.0 as usize];
    let inv_q = &ONTOLOGY_NQUINS[c.invariant_quin_span.0 as usize];
    let params = f.params.iter().map(|param| {
        json!({
            "name": param.name,
            "kind": format!("{:?}", param.kind),
            "min_elems": param.min_elems,
            "max_elems": param.max_elems,
        })
    }).collect::<Vec<_>>();
    let param_qudt_bounds = morphism_param_qudt_bounds(m.id)
        .iter()
        .map(|param| {
            let bounded = param.has_numeric_bounds == 1;
            let unit = vibescript_abi::qudt_units::normalize_qudt_unit(param.qudt_unit_iri);
            json!({
                "name": param.name,
                "qudt_unit_iri": unit.map_or(param.qudt_unit_iri, |unit| unit.iri),
                "qudt_dimension_iri": unit.map(|unit| unit.dimension_iri),
                "qudt_conversion_multiplier": unit.map(|unit| unit.conversion_multiplier()),
                "has_numeric_bounds": bounded,
                "min_inclusive": bounded.then(|| param.min_f64()),
                "max_inclusive": bounded.then(|| param.max_f64()),
            })
        })
        .collect::<Vec<_>>();
    json!({
        "id": m.id,
        "aliases": m.aliases,
        "category": m.category,
        "morphism": m.morphism,
        "owner": m.owner,
        "summary": m.summary,
        "arguments": m.arguments,
        "agentic_utility": {
            "domain": m.domain,
            "codomain": m.codomain,
            "morphism_kind": m.morphism_kind,
            "teleology": m.teleology,
            "units_and_frames": m.units_and_frames,
            "composable_with": m.composable_with,
            "human_preview_affordance": m.human_preview_affordance,
        },
        "ontological_contract": {
            "canonical_iri": f.canonical_iri.iri,
            "iri_fnv1a_hash": format!("{:016x}", f.canonical_iri.fnv1a_hash),
            "stable_id": {
                "sub_namespace_id": f.stable_id.sub_namespace_id,
                "func_id": f.stable_id.func_id,
            },
            "contract_digest_sha256": hex_bytes(&c.contract_digest),
            "schema_hash": format!("{:016x}", c.schema_hash),
            "effects": effect_names(f.effects),
            "effect_mask": f.effects.0,
            "determinism": format!("{:?}", f.determinism),
            "reversibility": format!("{:?}", f.reversibility),
            "params": params,
            "param_qudt_bounds": param_qudt_bounds,
            "envelope": {
                "max_ticks": f.envelope.max_ticks,
                "max_scratch_bytes": f.envelope.max_scratch_bytes,
                "max_output_bytes": f.envelope.max_output_bytes,
            },
            "nquin48_triples": {
                "precondition": {
                    "span": [c.precondition_quin_span.0, c.precondition_quin_span.1],
                    "parity_verified": pre_q.verify_parity(),
                    "parity_word": format!("{:016x}", pre_q.parity()),
                },
                "postcondition": {
                    "span": [c.postcondition_quin_span.0, c.postcondition_quin_span.1],
                    "parity_verified": post_q.verify_parity(),
                    "parity_word": format!("{:016x}", post_q.parity()),
                },
                "invariant": {
                    "span": [c.invariant_quin_span.0, c.invariant_quin_span.1],
                    "parity_verified": inv_q.verify_parity(),
                    "parity_word": format!("{:016x}", inv_q.parity()),
                },
            }
        }
    })
}

#[cfg(test)]
mod descriptor_metadata_tests {
    use super::*;
    use vibescript_abi::{DeterminismGuarantee, ReversibilityKind, StableFuncId};

    #[test]
    fn catalog_json_reports_custom_abi_metadata() {
        const PARAMS: &[ParamSpec] = &[ParamSpec::scalar("padding", PrimitiveKind::F64)];
        const EFFECTS: EffectSet = EffectSet::GRAPH_READ.union(EffectSet::HARDWARE_IO);
        let mut sample = *resolve_morphism("hypermedia.manifold.mesh_to_sdf_brick").unwrap();
        let original = sample.abi_descriptor;
        let span_index = original.contract.precondition_quin_span.0 / 3;
        sample.abi_descriptor = morphism_func!(
            original.name,
            original.canonical_iri.iri,
            original.stable_id.sub_namespace_id,
            original.stable_id.func_id,
            sample.domain,
            span_index,
            PARAMS,
            EFFECTS,
            DeterminismGuarantee::DeterministicTolerance,
            ReversibilityKind::StagedReversible,
        );

        let json = morphism_to_json(&sample);
        let contract = &json["ontological_contract"];
        assert_eq!(contract["effects"], "GRAPH_READ | HARDWARE_IO");
        assert_eq!(contract["effect_mask"], EFFECTS.0);
        assert_eq!(contract["determinism"], "DeterministicTolerance");
        assert_eq!(contract["reversibility"], "StagedReversible");
        assert_eq!(
            contract["params"],
            json!([{"name": "padding", "kind": "F64", "min_elems": 1, "max_elems": 1}])
        );
        assert_eq!(
            contract["param_qudt_bounds"][1],
            json!({
                "name": "padding",
                "qudt_unit_iri": "http://qudt.org/vocab/unit/M",
                "qudt_dimension_iri": "http://qudt.org/vocab/dimensionvector/A0E0L1I0M0H0T0D0",
                "qudt_conversion_multiplier": 1.0,
                "has_numeric_bounds": true,
                "min_inclusive": 0.01,
                "max_inclusive": 10.0,
            })
        );
        let alias = sample.aliases.first().unwrap();
        assert_eq!(
            morphism_param_qudt_bounds(alias),
            morphism_param_qudt_bounds(sample.id),
        );
        assert!(morphism_param_qudt_bounds("unknown").is_empty());
    }
}

/// Serializes morphisms filtered by optional `category` (`synth.ontology.morphisms`).
pub fn morphisms_json(category: Option<&str>) -> Value {
    let filtered: Vec<_> = MORPHISMS
        .iter()
        .filter(|m| category.is_none_or(|cat| m.category == cat))
        .map(morphism_to_json)
        .collect();
    json!({
        "schema": "hypermedia.categorical-morphisms/v1",
        "filter_category": category,
        "count": filtered.len(),
        "morphisms": filtered,
    })
}
