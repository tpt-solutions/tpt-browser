// SPDX-License-Identifier: MIT OR Apache-2.0
//! Tree contract (spec.txt §7.2).
//!
//! `tpt-css`, `tpt-layout-web` and `tpt-paint` read an abstract tree, never the
//! DOM. The core attaches no HTML meaning to names, attributes or states. The
//! adapter declares case sensitivity through [`QualifiedName`]. The core never
//! mutates the tree.
//!
//! Deviation from the spec text: `inline_style` returns `Self::Declarations`, an
//! associated type. The declaration block type is owned by `tpt-css`, which is
//! not a dependency of this repo yet.

use alloc::string::String;
use alloc::vec::Vec;

use super::ids::NodeId;

/// Kind of a tree node. Core logic branches on this, never on tag names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NodeKind {
    Document,
    Element,
    Text,
    Comment,
    Other,
}

/// Whether the adapter matches names case-sensitively.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NameCase {
    Sensitive,
    Insensitive,
}

/// A name as the adapter stores it, with the adapter's case rule.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct QualifiedName {
    pub local: String,
    pub case: NameCase,
}

impl QualifiedName {
    /// Builds a name with the adapter's case rule.
    pub fn new(local: impl Into<String>, case: NameCase) -> Self {
        Self {
            local: local.into(),
            case,
        }
    }

    /// Whether this name equals `other` under this name's case rule.
    pub fn matches(&self, other: &str) -> bool {
        match self.case {
            NameCase::Sensitive => self.local == other,
            NameCase::Insensitive => self.local.eq_ignore_ascii_case(other),
        }
    }
}

/// Namespace identifier. `NamespaceId::NULL` is the no-namespace value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct NamespaceId(pub u32);

impl NamespaceId {
    /// The no-namespace value.
    pub const NULL: NamespaceId = NamespaceId(0);
}

/// Attributes of one element, in document order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Attributes {
    pairs: Vec<(QualifiedName, String)>,
}

impl Attributes {
    /// An empty attribute list.
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends an attribute. Duplicate names are the adapter's responsibility.
    pub fn push(&mut self, name: QualifiedName, value: impl Into<String>) {
        self.pairs.push((name, value.into()));
    }

    /// The first attribute whose name matches `name` under its case rule.
    pub fn get(&self, name: &str) -> Option<&str> {
        self.pairs
            .iter()
            .find(|(n, _)| n.matches(name))
            .map(|(_, v)| v.as_str())
    }

    /// All attributes in document order.
    pub fn iter(&self) -> impl Iterator<Item = (&QualifiedName, &str)> {
        self.pairs.iter().map(|(n, v)| (n, v.as_str()))
    }
}

/// Dynamic element state, as bit flags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ElementState(u32);

impl ElementState {
    pub const NONE: ElementState = ElementState(0);
    pub const HOVER: ElementState = ElementState(1 << 0);
    pub const ACTIVE: ElementState = ElementState(1 << 1);
    pub const FOCUS: ElementState = ElementState(1 << 2);
    pub const CHECKED: ElementState = ElementState(1 << 3);
    pub const DISABLED: ElementState = ElementState(1 << 4);

    /// Whether every flag in `other` is set in `self`.
    pub fn contains(self, other: ElementState) -> bool {
        self.0 & other.0 == other.0
    }

    /// The union of two states.
    pub fn union(self, other: ElementState) -> ElementState {
        ElementState(self.0 | other.0)
    }
}

/// Scope root for `@scope`, if the node is inside one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScopeInfo {
    pub scope_root: Option<NodeId>,
}

/// Shadow-tree position of a node.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShadowInfo {
    /// The shadow host, when the node sits inside a shadow tree.
    pub host: Option<NodeId>,
}

/// Text direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Direction {
    Ltr,
    Rtl,
}

/// The abstract tree the style, layout and paint layers read.
pub trait StyleTree {
    /// Parsed declarations for inline styles. Owned by `tpt-css`.
    type Declarations;

    fn root(&self) -> NodeId;
    fn parent(&self, n: NodeId) -> Option<NodeId>;
    fn children(&self, n: NodeId) -> &[NodeId];
    fn kind(&self, n: NodeId) -> NodeKind;
    fn name(&self, n: NodeId) -> &QualifiedName;
    fn namespace(&self, n: NodeId) -> NamespaceId;
    fn attributes(&self, n: NodeId) -> &Attributes;
    fn state(&self, n: NodeId) -> ElementState;
    fn inline_style(&self, n: NodeId) -> Option<&Self::Declarations>;
    fn scope(&self, n: NodeId) -> ScopeInfo;
    fn shadow(&self, n: NodeId) -> ShadowInfo;
    fn language(&self, n: NodeId) -> Option<&str>;
    fn direction(&self, n: NodeId) -> Option<Direction>;
}

#[cfg(test)]
mod tests {
    use super::super::ids::ArenaId;
    use super::*;
    use std::collections::BTreeMap;

    /// Minimal in-memory tree used only to exercise the trait contract.
    struct TestTree {
        nodes: BTreeMap<NodeId, TestNode>,
        root: NodeId,
    }

    struct TestNode {
        parent: Option<NodeId>,
        children: Vec<NodeId>,
        kind: NodeKind,
        name: QualifiedName,
        attrs: Attributes,
    }

    impl StyleTree for TestTree {
        type Declarations = String;

        fn root(&self) -> NodeId {
            self.root
        }
        fn parent(&self, n: NodeId) -> Option<NodeId> {
            self.nodes.get(&n)?.parent
        }
        fn children(&self, n: NodeId) -> &[NodeId] {
            self.nodes.get(&n).map_or(&[], |t| t.children.as_slice())
        }
        fn kind(&self, n: NodeId) -> NodeKind {
            self.nodes.get(&n).map_or(NodeKind::Other, |t| t.kind)
        }
        fn name(&self, n: NodeId) -> &QualifiedName {
            &self.nodes[&n].name
        }
        fn namespace(&self, _n: NodeId) -> NamespaceId {
            NamespaceId::NULL
        }
        fn attributes(&self, n: NodeId) -> &Attributes {
            &self.nodes[&n].attrs
        }
        fn state(&self, _n: NodeId) -> ElementState {
            ElementState::NONE
        }
        fn inline_style(&self, _n: NodeId) -> Option<&String> {
            None
        }
        fn scope(&self, _n: NodeId) -> ScopeInfo {
            ScopeInfo::default()
        }
        fn shadow(&self, _n: NodeId) -> ShadowInfo {
            ShadowInfo::default()
        }
        fn language(&self, _n: NodeId) -> Option<&str> {
            None
        }
        fn direction(&self, _n: NodeId) -> Option<Direction> {
            None
        }
    }

    fn sample() -> TestTree {
        let doc = NodeId::from_parts(0, 0);
        let html = NodeId::from_parts(1, 0);
        let mut attrs = Attributes::new();
        attrs.push(QualifiedName::new("ID", NameCase::Insensitive), "main");
        let mut nodes = BTreeMap::new();
        nodes.insert(
            doc,
            TestNode {
                parent: None,
                children: vec![html],
                kind: NodeKind::Document,
                name: QualifiedName::new("", NameCase::Sensitive),
                attrs: Attributes::new(),
            },
        );
        nodes.insert(
            html,
            TestNode {
                parent: Some(doc),
                children: vec![],
                kind: NodeKind::Element,
                name: QualifiedName::new("html", NameCase::Insensitive),
                attrs,
            },
        );
        TestTree { nodes, root: doc }
    }

    #[test]
    fn parent_and_children_agree() {
        let tree = sample();
        let html = tree.children(tree.root())[0];
        assert_eq!(tree.parent(html), Some(tree.root()));
        assert_eq!(tree.parent(tree.root()), None);
        assert_eq!(tree.kind(html), NodeKind::Element);
    }

    #[test]
    fn attribute_lookup_follows_adapter_case_rule() {
        let tree = sample();
        let html = tree.children(tree.root())[0];
        assert_eq!(tree.attributes(html).get("id"), Some("main"));
        assert_eq!(tree.attributes(html).get("missing"), None);
    }

    #[test]
    fn sensitive_names_do_not_fold_case() {
        let name = QualifiedName::new("Foo", NameCase::Sensitive);
        assert!(name.matches("Foo"));
        assert!(!name.matches("foo"));
        let folded = QualifiedName::new("Foo", NameCase::Insensitive);
        assert!(folded.matches("FOO"));
    }

    #[test]
    fn element_state_flags_combine() {
        let s = ElementState::HOVER.union(ElementState::FOCUS);
        assert!(s.contains(ElementState::HOVER));
        assert!(s.contains(ElementState::FOCUS));
        assert!(!s.contains(ElementState::ACTIVE));
        assert!(!ElementState::NONE.contains(ElementState::HOVER));
    }
}
