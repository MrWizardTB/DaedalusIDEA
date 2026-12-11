//! tree-sitter tree → [`PsiFile`]: kinds, names and bindings.

use daedalus_lang::Language;
use daedalus_psi_core::{PsiBuilder, PsiElement, PsiFile, PsiKind, RawKind, TextRange};
use tree_sitter::{Node, Tree};

/// Build the PSI of `text` from its parse `tree`. `text` must be the text
/// the tree was parsed from.
pub fn psi_from_tree(language: Language, text: &str, tree: &Tree, version: u64) -> PsiFile {
    let root = tree.root_node();
    let mut b = PsiBuilder::new(language.display_name(), text, version, root.kind());
    let python = language == Language::Python;
    // Raw kinds interned once per grammar kind id.
    let mut raw: Vec<Option<RawKind>> = vec![None; tree.language().node_kind_count()];
    // Open elements below the root: (ts node, psi element).
    let mut stack: Vec<(Node<'_>, PsiElement)> = Vec::new();
    let mut cursor = tree.walk();
    if !cursor.goto_first_child() {
        return b.finish();
    }
    loop {
        let node = cursor.node();
        let included = node.is_named() || node.is_missing();
        if included {
            let id = node.kind_id() as usize;
            let rk = match raw.get(id).copied().flatten() {
                Some(k) => k,
                None => {
                    let k = b.intern(node.kind());
                    if let Some(slot) = raw.get_mut(id) {
                        *slot = Some(k);
                    }
                    k
                }
            };
            let e = open(&mut b, &stack, node, rk, root, python);
            stack.push((node, e));
            if cursor.goto_first_child() {
                continue;
            }
            stack.pop();
            b.close();
        }
        // Next sibling, else up (closing what we leave).
        loop {
            if cursor.goto_next_sibling() {
                break;
            }
            if !cursor.goto_parent() || cursor.node().id() == root.id() {
                return b.finish();
            }
            stack.pop();
            b.close();
        }
    }
}

fn range(n: Node<'_>) -> TextRange {
    TextRange::from_usize(n.start_byte()..n.end_byte())
}

fn open<'t>(
    b: &mut PsiBuilder,
    stack: &[(Node<'t>, PsiElement)],
    node: Node<'t>,
    raw: RawKind,
    root: Node<'t>,
    python: bool,
) -> PsiElement {
    let mut kind = classify(node);
    // Context: methods live in types and impls; properties in functions
    // are locals; a declarator inside a field is that field.
    let owner = stack
        .iter()
        .rev()
        .map(|(_, e)| b.kind(*e))
        .find(|k| k.is_callable() || k.is_container());
    match kind {
        PsiKind::Function if owner.is_some_and(PsiKind::is_container) => {
            // Closures and lambdas inside methods stay functions.
            if !is_anonymous_function(node.kind()) {
                kind = PsiKind::Method;
            }
        }
        PsiKind::Field
            if node.kind() == "property_declaration" && owner.is_some_and(PsiKind::is_callable) =>
        {
            kind = PsiKind::Variable;
        }
        PsiKind::Variable
            if stack
                .last()
                .is_some_and(|(_, p)| b.kind(*p) == PsiKind::Field) =>
        {
            kind = PsiKind::Other;
        }
        PsiKind::Variable | PsiKind::Field if node.kind() == "assignment" => {
            // Only `name = …` declares; `a.b = …` / `a[i] = …` do not.
            if node
                .child_by_field_name("left")
                .is_none_or(|l| l.kind() != "identifier")
            {
                kind = PsiKind::Other;
            } else if owner.is_some_and(PsiKind::is_type) {
                kind = PsiKind::Field;
            }
        }
        _ => {}
    }
    let e = b.open_raw(kind, raw, range(node));
    if (kind.is_declaration() || matches!(kind, PsiKind::Impl | PsiKind::Call))
        && let Some(n) = name_node(node, kind)
    {
        b.set_name(e, range(n));
    }
    if kind == PsiKind::Identifier && binds(node, stack, root) {
        let scope = binding_scope(b, stack, python);
        b.mark_binding(e, scope);
    }
    e
}

fn is_anonymous_function(k: &str) -> bool {
    matches!(
        k,
        "closure_expression"
            | "lambda"
            | "arrow_function"
            | "function_expression"
            | "func_literal"
            | "anonymous_function"
            | "lambda_expression"
    )
}

/// The normalized kind of a tree-sitter node (before context fixes).
pub fn classify(node: Node<'_>) -> PsiKind {
    if node.is_error() || node.is_missing() {
        return PsiKind::Error;
    }
    use PsiKind::*;
    // C/C++ `struct x;` / `struct x v;` mention a type; only bodies declare.
    if matches!(
        node.kind(),
        "struct_specifier" | "enum_specifier" | "union_specifier" | "class_specifier"
    ) && node.child_by_field_name("body").is_none()
    {
        return Other;
    }
    match node.kind() {
        "mod_item" | "namespace_definition" | "internal_module" | "module_declaration" => Module,
        "class_declaration"
        | "class_definition"
        | "class_specifier"
        | "abstract_class_declaration"
        | "object_declaration"
        | "companion_object"
        | "class"
        | "type_item"
        | "type_alias_declaration"
        | "type_alias" => Class,
        "struct_item" | "struct_specifier" | "union_item" | "union_specifier"
        | "record_declaration" => Struct,
        "enum_item" | "enum_declaration" | "enum_specifier" => Enum,
        "trait_item" | "interface_declaration" | "annotation_type_declaration" => Interface,
        "type_spec" => match node.child_by_field_name("type").map(|t| t.kind()) {
            Some("struct_type") => Struct,
            Some("interface_type") => Interface,
            _ => Class,
        },
        "impl_item" => Impl,
        "function_item"
        | "function_signature_item"
        | "function_definition"
        | "function_declaration"
        | "generator_function_declaration"
        | "function_expression"
        | "generator_function"
        | "function"
        | "arrow_function"
        | "lambda"
        | "lambda_expression"
        | "closure_expression"
        | "func_literal"
        | "anonymous_function"
        | "macro_definition" => Function,
        "method_declaration"
        | "method_definition"
        | "method_signature"
        | "abstract_method_signature"
        | "constructor_declaration"
        | "secondary_constructor" => Method,
        "field_declaration"
        | "enum_variant"
        | "public_field_definition"
        | "field_definition"
        | "property_signature"
        | "enum_constant"
        | "enum_entry"
        | "property_declaration"
        | "enumerator" => Field,
        "let_declaration"
        | "const_item"
        | "static_item"
        | "variable_declarator"
        | "short_var_declaration"
        | "var_spec"
        | "const_spec"
        | "init_declarator"
        | "assignment" => Variable,
        "parameter"
        | "self_parameter"
        | "variadic_parameter"
        | "formal_parameter"
        | "spread_parameter"
        | "required_parameter"
        | "optional_parameter"
        | "typed_parameter"
        | "default_parameter"
        | "typed_default_parameter"
        | "parameter_declaration"
        | "variadic_parameter_declaration"
        | "closure_parameters" => Parameter,
        "use_declaration"
        | "extern_crate_declaration"
        | "import_statement"
        | "import_from_statement"
        | "future_import_statement"
        | "import_declaration"
        | "import_header"
        | "preproc_include" => Import,
        "block"
        | "statement_block"
        | "compound_statement"
        | "declaration_list"
        | "class_body"
        | "field_declaration_list"
        | "enum_variant_list"
        | "enum_body"
        | "interface_body"
        | "constructor_body"
        | "function_body"
        | "enumerator_list" => Block,
        "call_expression"
        | "call"
        | "method_invocation"
        | "macro_invocation"
        | "new_expression"
        | "object_creation_expression" => Call,
        "identifier"
        | "field_identifier"
        | "type_identifier"
        | "property_identifier"
        | "private_property_identifier"
        | "shorthand_property_identifier"
        | "shorthand_property_identifier_pattern"
        | "simple_identifier"
        | "package_identifier"
        | "namespace_identifier"
        | "statement_identifier"
        | "name" => Identifier,
        "string_literal"
        | "raw_string_literal"
        | "string"
        | "template_string"
        | "interpreted_string_literal"
        | "raw_string"
        | "char_literal"
        | "character_literal"
        | "encapsed_string" => StringLiteral,
        "line_comment" | "block_comment" | "comment" | "doc_comment" => Comment,
        _ => Other,
    }
}

const IDENTS: &[&str] = &[
    "identifier",
    "field_identifier",
    "property_identifier",
    "private_property_identifier",
    "type_identifier",
    "simple_identifier",
    "name",
    "shorthand_property_identifier_pattern",
];

/// The node naming a declaration, impl or call.
fn name_node<'t>(node: Node<'t>, kind: PsiKind) -> Option<Node<'t>> {
    let field = |f: &str| node.child_by_field_name(f);
    let ident = |n: Option<Node<'t>>| n.filter(|n| IDENTS.contains(&n.kind()));
    match node.kind() {
        "impl_item" => return field("type"),
        "assignment" => return ident(field("left")),
        "let_declaration" | "parameter" => return ident(field("pattern")),
        "self_parameter" => return node.named_child(0).or(Some(node)),
        "const_element" => return node.named_child(0),
        "method_invocation" => return field("name"),
        "macro_invocation" => return field("macro"),
        "new_expression" => return field("constructor"),
        _ => {}
    }
    if kind == PsiKind::Call {
        let mut f = field("function")?;
        // `a.b()` / `a::b()` name the call after the last part.
        for _ in 0..4 {
            if IDENTS.contains(&f.kind()) {
                return Some(f);
            }
            f = f
                .child_by_field_name("field")
                .or_else(|| f.child_by_field_name("property"))
                .or_else(|| f.child_by_field_name("attribute"))
                .or_else(|| f.child_by_field_name("name"))
                .or_else(|| f.child_by_field_name("function"))?;
        }
        return None;
    }
    if let Some(n) = field("name") {
        return Some(n);
    }
    if let Some(mut d) = field("declarator") {
        for _ in 0..8 {
            if matches!(
                d.kind(),
                "identifier"
                    | "field_identifier"
                    | "qualified_identifier"
                    | "destructor_name"
                    | "operator_name"
            ) {
                return Some(d);
            }
            if let Some(n) = d.child_by_field_name("name") {
                return Some(n);
            }
            d = d.child_by_field_name("declarator")?;
        }
        return None;
    }
    // Breadth-first, skipping type positions and bodies.
    let mut queue = std::collections::VecDeque::from([(node, 0)]);
    while let Some((n, depth)) = queue.pop_front() {
        if depth > 0 && IDENTS.contains(&n.kind()) {
            return Some(n);
        }
        if depth >= 3 {
            continue;
        }
        let mut c = n.walk();
        for child in n.named_children(&mut c) {
            let k = child.kind();
            if k.contains("type") && k != "type_identifier"
                || k.ends_with("body")
                || k.contains("block")
                || k == "value"
            {
                continue;
            }
            queue.push_back((child, depth + 1));
        }
    }
    None
}

/// A function-like node: a scope for parameters and locals (as in
/// `daedalus_lang::ls_nav`).
fn is_function(k: &str) -> bool {
    (k.contains("function")
        || k.contains("method")
        || k.contains("lambda")
        || k.contains("closure")
        || k.contains("constructor")
        || k == "func_literal"
        || k == "block_argument"
        || k == "do_block")
        && !k.contains("call")
        && !k.contains("type")
        && !k.contains("signature")
        && !k.contains("modifier")
        && !k.contains("reference")
        && !k.contains("invocation")
        && !k.contains("parameter")
        && !k.contains("arguments")
        && !k.ends_with("_name")
}

/// Node kinds that bind a name in the enclosing scope.
fn is_binder(kind: &str) -> bool {
    [
        "parameter",
        "let_declaration",
        "variable_declarator",
        "short_var_declaration",
        "var_spec",
        "local_variable_declaration",
        "variable_declaration",
        "assignment",
        "for_statement",
        "for_in_clause",
        "for_in_statement",
        "for_expression",
        "catch",
        "with_item",
        "init_declarator",
        "property_declaration",
        "local_declaration",
        "match_arm",
        "if_let",
        "let_condition",
        "binding",
        "const_item",
        "static_item",
        "const_spec",
    ]
    .iter()
    .any(|b| kind.contains(b))
}

/// Whether identifier `leaf` is the name a binder introduces (not a type,
/// a default value or a right-hand side). Same rules as
/// `daedalus_lang::ls_nav`, but over the builder's ancestor stack instead
/// of `Node::parent` (which walks from the root on every call).
fn binds(leaf: Node<'_>, stack: &[(Node<'_>, PsiElement)], root: Node<'_>) -> bool {
    if !matches!(
        leaf.kind(),
        "identifier" | "simple_identifier" | "name" | "variable_name"
    ) {
        return false;
    }
    let contains = |outer: Option<Node<'_>>| {
        outer
            .is_some_and(|o| o.start_byte() <= leaf.start_byte() && leaf.end_byte() <= o.end_byte())
    };
    // `stack` holds the leaf's ancestors (the leaf is not open yet).
    let scope = stack
        .iter()
        .rev()
        .map(|(n, _)| *n)
        .find(|n| is_function(n.kind()))
        .unwrap_or(root);
    for (x, _) in stack.iter().rev().take(4) {
        let x = *x;
        if x.id() == scope.id() {
            return false;
        }
        let k = x.kind();
        if is_binder(k) {
            if k.contains("assignment") || k.contains("for_") || k.contains("with") {
                return contains(x.child_by_field_name("left"))
                    || contains(x.child_by_field_name("pattern"))
                    || contains(x.child_by_field_name("alias"));
            }
            for f in [
                "type",
                "value",
                "default_value",
                "body",
                "right",
                "condition",
            ] {
                if contains(x.child_by_field_name(f)) {
                    return false;
                }
            }
            return true;
        }
        if is_function(k) || k.contains("call") || k.contains("block") || k.contains("body") {
            return false;
        }
    }
    false
}

/// Where a binding's name is visible: the function (or class, module,
/// file) in Python, the innermost scope element elsewhere.
fn binding_scope(b: &PsiBuilder, stack: &[(Node<'_>, PsiElement)], python: bool) -> PsiElement {
    stack
        .iter()
        .rev()
        .map(|(_, e)| *e)
        .find(|e| {
            let k = b.kind(*e);
            if python {
                k.is_callable() || k.is_container()
            } else {
                k.is_scope()
            }
        })
        .unwrap_or(PsiElement::ROOT)
}
