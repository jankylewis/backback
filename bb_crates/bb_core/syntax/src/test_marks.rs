use ropey::Rope;
use tree_sitter::{Node, Tree, TreeCursor};

/// A C# method carrying a test attribute ([`is_test_attribute`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TestMethod {
    /// Zero-based method declaration line (its first attribute's).
    pub line: usize,
    /// Zero-based line of the method's end (its body's closing brace).
    pub end_line: usize,
    /// Declared method name.
    pub name: String,
    /// The classes around it, outermost first, joined by `+` as a test's
    /// full name has them: `Outer+Inner`.
    pub class: String,
    /// The namespace around it (block or file-scoped), empty when none: a
    /// test's full name is `namespace.class.name` (BB-BUG-108).
    pub namespace: String,
    /// Its source from the first attribute through its name: what the Tests
    /// filter also searches, so an ADO case id or a display name finds it.
    pub head: String,
}

/// The attributes that make a method a test, without `Attribute` and any
/// namespace: NUnit, xUnit, `MSTest` and Apex (`[ApexTest]`, BB-BUG-100).
const TEST_ATTRIBUTES: [&str; 8] = [
    "Test",
    "TestCase",
    "TestCaseSource",
    "Theory",
    "Fact",
    "TestMethod",
    "DataTestMethod",
    "ApexTest",
];

/// Whether the attribute written as `name` (`NUnit.Framework.Test`,
/// `ApexTestAttribute`) makes its method a test.
#[must_use]
pub fn is_test_attribute(name: &str) -> bool {
    let last: &str = name.rsplit('.').next().unwrap_or(name);
    let bare: &str = last.strip_suffix("Attribute").unwrap_or(last);
    TEST_ATTRIBUTES.contains(&bare)
}

/// Find test declarations from syntax nodes, excluding comments and strings.
#[must_use]
pub fn test_methods(tree: &Tree, source: &Rope) -> Vec<TestMethod> {
    let mut found: Vec<TestMethod> = Vec::new();
    visit(tree.root_node(), source, &mut found);
    found
}

fn visit(node: Node<'_>, source: &Rope, found: &mut Vec<TestMethod>) {
    if node.kind() == "method_declaration" && has_test_attribute(node, source) {
        if let Some(found_one) = test_method(node, source) {
            found.push(found_one);
        }
    }
    let mut cursor: TreeCursor<'_> = node.walk();
    for child in node.named_children(&mut cursor) {
        visit(child, source, found);
    }
}

fn test_method(node: Node<'_>, source: &Rope) -> Option<TestMethod> {
    let name_node: Node<'_> = node.child_by_field_name("name")?;
    let head: Option<String> = (name_node.end_byte() <= source.len_bytes()).then(|| {
        source
            .byte_slice(node.start_byte()..name_node.end_byte())
            .to_string()
    });
    Some(TestMethod {
        line: node.start_position().row,
        end_line: node.end_position().row,
        name: node_text(name_node, source)?,
        class: classes(node, source),
        namespace: namespace(node, source),
        head: head?,
    })
}

/// The type declarations around `node`, outermost first, joined by `+`.
fn classes(node: Node<'_>, source: &Rope) -> String {
    let mut names: Vec<String> = Vec::new();
    let mut at: Option<Node<'_>> = node.parent();
    while let Some(parent) = at {
        if matches!(
            parent.kind(),
            "class_declaration" | "record_declaration" | "struct_declaration"
        ) {
            if let Some(name) = parent
                .child_by_field_name("name")
                .and_then(|name: Node<'_>| node_text(name, source))
            {
                names.push(name);
            }
        }
        at = parent.parent();
    }
    names.reverse();
    names.join("+")
}

/// The namespaces around `node`, outermost first, joined by `.`; a
/// file-scoped `namespace N;` is a sibling before the type, not a parent.
fn namespace(node: Node<'_>, source: &Rope) -> String {
    let mut names: Vec<String> = Vec::new();
    let mut at: Option<Node<'_>> = node.parent();
    while let Some(parent) = at {
        if parent.kind() == "namespace_declaration" {
            names.extend(
                parent
                    .child_by_field_name("name")
                    .and_then(|n: Node<'_>| node_text(n, source)),
            );
        }
        if parent.kind() == "compilation_unit" {
            let mut cursor: TreeCursor<'_> = parent.walk();
            let scoped: Option<String> = parent
                .named_children(&mut cursor)
                .find(|child: &Node<'_>| child.kind() == "file_scoped_namespace_declaration")
                .and_then(|decl: Node<'_>| decl.child_by_field_name("name"))
                .and_then(|n: Node<'_>| node_text(n, source));
            names.extend(scoped);
        }
        at = parent.parent();
    }
    names.reverse();
    names.join(".")
}

fn has_test_attribute(node: Node<'_>, source: &Rope) -> bool {
    let mut cursor: TreeCursor<'_> = node.walk();
    for list in node.named_children(&mut cursor) {
        if list.kind() != "attribute_list" {
            continue;
        }
        let mut attrs: TreeCursor<'_> = list.walk();
        for attr in list.named_children(&mut attrs) {
            let name: Option<String> = attr
                .child_by_field_name("name")
                .and_then(|name: Node<'_>| node_text(name, source));
            if name.as_deref().is_some_and(is_test_attribute) {
                return true;
            }
        }
    }
    false
}

fn node_text(node: Node<'_>, source: &Rope) -> Option<String> {
    (node.end_byte() <= source.len_bytes())
        .then(|| source.byte_slice(node.byte_range()).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Syntax;

    #[test]
    fn finds_test_methods_but_not_comment_text() {
        let source: &str = "class C { // [Test] void Fake() {}\n[Test] void Pass() {}\n[TestCase(1)] void Case(int n) {}\nvoid Plain() {} }";
        let mut syntax: Syntax = Syntax::new().unwrap();
        let tree: Tree = syntax.parse(source, None).unwrap();
        assert_eq!(
            test_methods(&tree, &Rope::from_str(source)),
            vec![
                TestMethod {
                    line: 1,
                    end_line: 1,
                    name: String::from("Pass"),
                    class: String::from("C"),
                    namespace: String::new(),
                    head: String::from("[Test] void Pass"),
                },
                TestMethod {
                    line: 2,
                    end_line: 2,
                    name: String::from("Case"),
                    class: String::from("C"),
                    namespace: String::new(),
                    head: String::from("[TestCase(1)] void Case"),
                },
            ]
        );
    }

    /// BB-BUG-074: a test spans its attribute through its body's brace, so
    /// a right-click in the method after it is not inside it.
    #[test]
    fn a_test_spans_its_attribute_through_its_closing_brace() {
        let source: &str = "class C\n{\n    [Test]\n    public async Task Spec()\n    {\n        await Task.Yield();\n    }\n\n    void Helper() { }\n}\n";
        let mut syntax: Syntax = Syntax::new().unwrap();
        let tree: Tree = syntax.parse(source, None).unwrap();
        let found: Vec<TestMethod> = test_methods(&tree, &Rope::from_str(source));
        let spans: Vec<(usize, usize)> = found
            .iter()
            .map(|m: &TestMethod| (m.line, m.end_line))
            .collect();
        assert_eq!(spans, vec![(2, 6)]);
    }

    /// BB-BUG-100: an Apex spec (`[ApexTest]`, as every NMC spec) is a test;
    /// its head holds its ADO case id and display name.
    #[test]
    fn an_apex_test_is_a_test_with_its_case_id_in_its_head() {
        let source: &str = "namespace N;\npublic class Outer\n{\n    public sealed class Spec\n    {\n        [ApexTest(DisplayName = \"[TC 60574] Smk\")]\n        [AdoCase(60574)]\n        public async Task Smk_Green()\n        {\n        }\n    }\n}\n";
        let mut syntax: Syntax = Syntax::new().unwrap();
        let tree: Tree = syntax.parse(source, None).unwrap();
        let found: Vec<TestMethod> = test_methods(&tree, &Rope::from_str(source));
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!((found[0].line, found[0].end_line), (5, 9));
        assert_eq!(found[0].name, "Smk_Green");
        assert_eq!(found[0].class, "Outer+Spec");
        assert_eq!(found[0].namespace, "N", "file-scoped");
        let block: &str = "namespace A { namespace B.C { class K { [Test] void T() {} } } }";
        let tree: Tree = syntax.parse(block, None).unwrap();
        let found_block: Vec<TestMethod> = test_methods(&tree, &Rope::from_str(block));
        assert_eq!(found_block[0].namespace, "A.B.C");
        assert!(
            found[0].head.contains("[AdoCase(60574)]"),
            "{}",
            found[0].head
        );
        assert!(found[0].head.ends_with("Smk_Green"), "{}", found[0].head);
    }

    #[test]
    fn every_runner_test_attribute_counts_and_no_other() {
        for name in [
            "Test",
            "NUnit.Framework.TestCase",
            "TestCaseSource",
            "Fact",
            "Theory",
            "TestMethod",
            "DataTestMethod",
            "ApexTest",
            "ApexTestAttribute",
        ] {
            assert!(is_test_attribute(name), "{name}");
        }
        for name in ["AdoCase", "TestFixture", "Topic", "Testing", "SetUp"] {
            assert!(!is_test_attribute(name), "{name}");
        }
    }
}
