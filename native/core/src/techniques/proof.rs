use super::Fact;
use serde::Serialize;

/// Presentation evidence for an already selected deduction. These values do not
/// participate in candidate search, validation or application.
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Proof {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<ProofGroup>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub paths: Vec<ProofPath>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub branches: Vec<ProofBranch>,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ProofRole {
    Base,
    Cover,
    Bridge,
    Endpoint,
    Pivot,
    Wing,
    Fin,
    Set,
    Target,
    Guardian,
    Assumption,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProofBranch {
    pub assumption: Fact,
    pub positive: bool,
    pub cells: Vec<usize>,
    pub depth: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contradiction: Option<ProofContradiction>,
}

#[derive(Debug, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ProofContradiction {
    Cell { cell: usize },
    House { house: usize, digit: u8 },
}

#[derive(Debug, Serialize)]
pub struct ProofGroup {
    pub role: ProofRole,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub cells: Vec<usize>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub candidates: Vec<Fact>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub houses: Vec<usize>,
}

impl ProofGroup {
    pub(super) fn new(role: ProofRole) -> Self {
        Self {
            role,
            cells: vec![],
            candidates: vec![],
            houses: vec![],
        }
    }

    pub(super) fn cells(mut self, cells: impl IntoIterator<Item = usize>) -> Self {
        self.cells.extend(cells);
        self
    }

    pub(super) fn candidates(mut self, candidates: impl IntoIterator<Item = Fact>) -> Self {
        self.candidates.extend(candidates);
        self
    }

    pub(super) fn houses(mut self, houses: impl IntoIterator<Item = usize>) -> Self {
        self.houses.extend(houses);
        self
    }
}

#[derive(Debug, Serialize)]
pub struct ProofNode {
    pub cells: Vec<usize>,
    pub digit: u8,
}

impl ProofNode {
    pub(super) fn single(cell: usize, digit: u8) -> Self {
        Self {
            cells: vec![cell],
            digit,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum LinkKind {
    Strong,
    Weak,
}

#[derive(Debug, Serialize)]
pub struct ProofPath {
    pub nodes: Vec<ProofNode>,
    /// Entry i connects nodes i and i+1.
    pub links: Vec<LinkKind>,
}

impl ProofPath {
    pub(super) fn alternating(
        nodes: impl IntoIterator<Item = ProofNode>,
        strong_first: bool,
    ) -> Self {
        let nodes: Vec<_> = nodes.into_iter().collect();
        let links = (0..nodes.len().saturating_sub(1))
            .map(|i| {
                if (i % 2 == 0) == strong_first {
                    LinkKind::Strong
                } else {
                    LinkKind::Weak
                }
            })
            .collect();
        Self { nodes, links }
    }
}
