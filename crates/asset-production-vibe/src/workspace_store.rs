//! Bounded workspace storage for retained inputs, typed artifacts, and encoded resources.
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use crate::*;

#[derive(Clone)]
pub(crate) enum WorkspaceEntry {
    Legacy(Arc<Artifact>),
    Typed(TypedArtifact),
}

impl WorkspaceEntry {
    pub(crate) fn kind(&self) -> &str {
        match self {
            Self::Legacy(artifact) => artifact.kind(),
            Self::Typed(artifact) => artifact.kind(),
        }
    }
}

/// Immutable artifacts are shared across tentative revisions. Failed source cells
/// never publish their workspace; old handles continue to refer to old artifacts.
#[derive(Clone, Default)]
pub struct AssetWorkspace {
    pub(crate) entries: Vec<WorkspaceEntry>,
    pub(crate) imported: Vec<Option<Arc<qualia_core_db::render::assets::ImportedMesh>>>,
    pub(crate) bytes: usize,
}
impl AssetWorkspace {
    pub fn encoded(&self, value: &Value) -> Result<&Resource, String> {
        match self.get(value)? {
            Artifact::Encoded(r) => Ok(r),
            _ => Err("Output requires an encoded resource handle".into()),
        }
    }
    pub(crate) fn get(&self, value: &Value) -> Result<&Artifact, String> {
        match self.get_entry(value)? {
            WorkspaceEntry::Legacy(item) => Ok(item),
            WorkspaceEntry::Typed(_) => Err("Expected an existing production artifact type".into()),
        }
    }
    pub fn typed(&self, value: &Value) -> Result<&TypedArtifact, String> {
        match self.get_entry(value)? {
            WorkspaceEntry::Typed(item) => Ok(item),
            WorkspaceEntry::Legacy(_) => Err("Expected a typed production artifact".into()),
        }
    }
    pub(crate) fn get_entry(&self, value: &Value) -> Result<&WorkspaceEntry, String> {
        let r = record(value)?;
        let index = integer(required(r, "handle")?, "handle")?;
        let item = self.entries.get(index).ok_or("Unknown production handle")?;
        if text(required(r, "type")?)? != item.kind() {
            return Err("Production handle type mismatch".into());
        }
        Ok(item)
    }
    pub(crate) fn insert(&mut self, artifact: Artifact, limits: &ToolLimits) -> Result<Value, String> {
        let bytes = artifact.bytes();
        self.insert_entry(WorkspaceEntry::Legacy(Arc::new(artifact)), bytes, limits)
    }
    pub(crate) fn insert_entry(
        &mut self,
        entry: WorkspaceEntry,
        bytes: usize,
        limits: &ToolLimits,
    ) -> Result<Value, String> {
        let total = self
            .bytes
            .checked_add(bytes)
            .ok_or("Workspace size overflow")?;
        if self.entries.len() >= limits.resources
            || total > limits.total_resource_bytes
            || bytes > limits.resource_bytes
        {
            return Err("Production workspace exceeds artifact/byte budget".into());
        }
        let handle = self.entries.len();
        let kind = entry.kind().to_owned();
        self.entries.push(entry);
        self.imported.push(None);
        self.bytes = total;
        Ok(Value::Record(BTreeMap::from([
            ("handle".into(), Value::U64(handle as u64)),
            ("type".into(), Value::String(kind)),
        ])))
    }
}

#[cfg(test)]
mod typed_workspace_tests {
    use super::*;
    use crate::artifact::artifact::ParticleSet;

    #[test]
    fn typed_revisions_share_payloads_and_enforce_byte_budgets() {
        let limits = ToolLimits {
            resources: 4,
            resource_bytes: 16,
            total_resource_bytes: 26,
            ..ToolLimits::default()
        };
        let cancel = AtomicBool::new(false);
        let mut host = AssetHost {
            workspace: AssetWorkspace::default(),
            inputs: &[],
            limits: &limits,
            cancel: &cancel,
            work: 0,
        };
        let original = Arc::new(ParticleSet {
            positions: vec![[1.0, 2.0, 3.0]],
            velocities: Vec::new(),
            mass_kg: Vec::new(),
            radii_m: Vec::new(),
        });
        let first = host
            .admit_artifact(TypedArtifact::ParticleSet(original.clone()))
            .unwrap();
        let snapshot = host.workspace.clone();
        let TypedArtifact::ParticleSet(shared) = snapshot.typed(&first).unwrap() else {
            panic!("expected a particle workspace handle");
        };
        assert!(Arc::ptr_eq(&original, shared));
        assert_eq!(host.workspace.bytes, 12);

        let mut revision = Arc::clone(shared);
        Arc::make_mut(&mut revision).positions[0][0] = 4.0;
        let second = host
            .admit_artifact(TypedArtifact::ParticleSet(revision.clone()))
            .unwrap();
        assert_eq!(original.positions[0][0], 1.0);
        assert!(snapshot.typed(&second).is_err());
        assert_eq!(host.workspace.bytes, 24);
        assert!(host.admit_artifact(TypedArtifact::ParticleSet(revision)).is_err());
        assert_eq!(host.workspace.bytes, 24);

        let encoded = host.admit_encoded("bin", vec![42, 43]).unwrap();
        assert_eq!(host.workspace.encoded(&encoded).unwrap().bytes, [42, 43]);
        assert!(host.workspace.typed(&encoded).is_err());
        assert!(host.workspace.encoded(&first).is_err());
        assert_eq!(host.workspace.bytes, 26);
    }
}

