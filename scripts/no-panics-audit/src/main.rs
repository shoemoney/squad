use proc_macro2::{Delimiter, Span, TokenStream, TokenTree};
use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};
use syn::{
    Attribute, Expr, Item,
    parse::Parser,
    spanned::Spanned,
    visit::{self, Visit},
};
fn cfg_value(meta: &syn::Meta) -> Option<bool> {
    match meta {
        syn::Meta::Path(p) if p.is_ident("test") => Some(false),
        syn::Meta::List(list) => {
            let items = syn::punctuated::Punctuated::<syn::Meta, syn::Token![,]>::parse_terminated
                .parse2(list.tokens.clone())
                .ok()?;
            let values: Vec<_> = items.iter().map(cfg_value).collect();
            if list.path.is_ident("not") && values.len() == 1 {
                return values[0].map(|x| !x);
            }
            if list.path.is_ident("all") {
                if values.contains(&Some(false)) {
                    return Some(false);
                }
                if values.iter().all(|x| *x == Some(true)) {
                    return Some(true);
                }
            }
            if list.path.is_ident("any") {
                if values.contains(&Some(true)) {
                    return Some(true);
                }
                if values.iter().all(|x| *x == Some(false)) {
                    return Some(false);
                }
            }
            None
        }
        _ => None,
    }
}
fn tests(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|a| a.path().segments.last().is_some_and(|p|p.ident=="test") ||
        (a.path().is_ident("cfg") && matches!(&a.meta,syn::Meta::List(l) if syn::parse2::<syn::Meta>(l.tokens.clone()).ok().as_ref().and_then(cfg_value)==Some(false))))
}
fn test_modules(
    items: &[Item],
    module_dir: &Path,
    file_dir: &Path,
    parent_test: bool,
    excluded: &mut BTreeSet<PathBuf>,
    dirs: &mut Vec<PathBuf>,
) {
    for item in items {
        let Item::Mod(module) = item else {
            continue;
        };
        let test = parent_test || tests(&module.attrs);
        let base = module_dir.join(module.ident.to_string());
        if let Some((_, children)) = &module.content {
            test_modules(children, &base, file_dir, test, excluded, dirs);
            continue;
        }
        if !test {
            continue;
        }
        dirs.push(base.clone());
        for a in &module.attrs {
            if a.path().is_ident("path") {
                if let syn::Meta::NameValue(v) = &a.meta {
                    if let Expr::Lit(l) = &v.value {
                        if let syn::Lit::Str(path) = &l.lit {
                            let p = file_dir.join(path.value());
                            excluded.insert(p.clone());
                            if p.file_name().is_some_and(|n| n == "mod.rs") {
                                if let Some(parent) = p.parent() {
                                    dirs.push(parent.to_path_buf());
                                }
                            }
                        }
                    }
                }
            }
        }
        excluded.insert(base.with_extension("rs"));
        excluded.insert(base.join("mod.rs"));
    }
}
fn attrs(item: &Item) -> &[Attribute] {
    match item {
        Item::Fn(v) => &v.attrs,
        Item::Mod(v) => &v.attrs,
        Item::Impl(v) => &v.attrs,
        Item::Struct(v) => &v.attrs,
        Item::Enum(v) => &v.attrs,
        Item::Const(v) => &v.attrs,
        Item::Static(v) => &v.attrs,
        Item::Type(v) => &v.attrs,
        Item::Trait(v) => &v.attrs,
        Item::Macro(v) => &v.attrs,
        _ => &[],
    }
}
struct Audit<'a> {
    source: &'a str,
    file: &'a str,
    phase: &'a str,
    mutating: bool,
    scopes: Vec<String>,
    rows: Vec<Value>,
    seen: BTreeSet<(String, usize, usize, usize, usize)>,
}
impl Audit<'_> {
    fn emit(&mut self, kind: &str, span: Span) {
        let start = span.start();
        let end = span.end();
        if !self
            .seen
            .insert((kind.into(), start.line, start.column, end.line, end.column))
        {
            return;
        }
        let range = span.byte_range();
        let snippet = self.source.get(range).unwrap_or("");
        self.rows.push(json!({"file":self.file,"phase":self.phase,"function":self.scopes.join("::"),"line":start.line,"column":start.column,"end_line":end.line,"end_column":end.column,"kind":kind,"access":if self.mutating {"mutable"} else {"read"},"expression":snippet,"status":"pending"}));
    }
    fn macro_tokens(&mut self, tokens: TokenStream, depth: usize) -> bool {
        if depth > 40 {
            return false;
        }
        if let Ok(expr) = syn::parse2::<Expr>(tokens.clone()) {
            self.visit_expr(&expr);
            return true;
        }
        if let Ok(exprs) = syn::punctuated::Punctuated::<Expr, syn::Token![,]>::parse_terminated
            .parse2(tokens.clone())
        {
            for expr in exprs {
                self.visit_expr(&expr);
            }
            return true;
        }
        let vec: Vec<_> = tokens.clone().into_iter().collect();
        if vec.len() == 1 {
            if let TokenTree::Group(g) = &vec[0] {
                return self.macro_tokens(g.stream(), depth + 1);
            }
        }
        let mut chunks: Vec<Vec<TokenTree>> = vec![vec![]];
        for token in vec {
            if matches!(&token,TokenTree::Punct(p) if p.as_char()==',') {
                chunks.push(vec![]);
            } else {
                chunks.last_mut().unwrap().push(token);
            }
        }
        if chunks.len() > 1 {
            let mut ok = true;
            for chunk in chunks {
                if !chunk.is_empty() {
                    ok &= self.macro_tokens(chunk.into_iter().collect(), depth + 1);
                }
            }
            return ok;
        }
        let chunk = &chunks[0];
        if let Some(at) = chunk
            .iter()
            .position(|t| matches!(t,TokenTree::Punct(p) if p.as_char()==':'))
        {
            if !chunk
                .get(at + 1)
                .is_some_and(|t| matches!(t,TokenTree::Punct(p) if p.as_char()==':'))
            {
                let before: TokenStream = chunk[..at].iter().cloned().collect();
                let after: TokenStream = chunk[at + 1..].iter().cloned().collect();
                return self.macro_tokens(before, depth + 1) & self.macro_tokens(after, depth + 1);
            }
        }
        for token in tokens {
            if let TokenTree::Group(g) = token {
                if matches!(
                    g.delimiter(),
                    Delimiter::Brace | Delimiter::Parenthesis | Delimiter::Bracket
                ) {
                    self.macro_tokens(g.stream(), depth + 1);
                }
            }
        }
        false
    }
}
impl<'ast> Visit<'ast> for Audit<'_> {
    fn visit_item(&mut self, n: &'ast Item) {
        if !tests(attrs(n)) {
            visit::visit_item(self, n);
        }
    }
    fn visit_item_fn(&mut self, n: &'ast syn::ItemFn) {
        if tests(&n.attrs) {
            return;
        }
        self.scopes.push(n.sig.ident.to_string());
        visit::visit_item_fn(self, n);
        self.scopes.pop();
    }
    fn visit_item_impl(&mut self, n: &'ast syn::ItemImpl) {
        let name = self
            .source
            .get(n.self_ty.span().byte_range())
            .unwrap_or("unknown")
            .to_owned();
        self.scopes.push(format!("impl {name}"));
        visit::visit_item_impl(self, n);
        self.scopes.pop();
    }
    fn visit_impl_item_fn(&mut self, n: &'ast syn::ImplItemFn) {
        if tests(&n.attrs) {
            return;
        }
        self.scopes.push(n.sig.ident.to_string());
        visit::visit_impl_item_fn(self, n);
        self.scopes.pop();
    }
    fn visit_item_mod(&mut self, n: &'ast syn::ItemMod) {
        if tests(&n.attrs) {
            return;
        }
        self.scopes.push(n.ident.to_string());
        visit::visit_item_mod(self, n);
        self.scopes.pop();
    }
    fn visit_expr_assign(&mut self, n: &'ast syn::ExprAssign) {
        let prior = self.mutating;
        self.mutating = true;
        self.visit_expr(&n.left);
        self.mutating = false;
        self.visit_expr(&n.right);
        self.mutating = prior;
    }
    fn visit_expr_binary(&mut self, n: &'ast syn::ExprBinary) {
        let prior = self.mutating;
        self.mutating = matches!(
            n.op,
            syn::BinOp::AddAssign(_)
                | syn::BinOp::SubAssign(_)
                | syn::BinOp::MulAssign(_)
                | syn::BinOp::DivAssign(_)
                | syn::BinOp::RemAssign(_)
                | syn::BinOp::ShlAssign(_)
                | syn::BinOp::ShrAssign(_)
        );
        self.visit_expr(&n.left);
        self.mutating = false;
        self.visit_expr(&n.right);
        self.mutating = prior;
    }
    fn visit_expr_reference(&mut self, n: &'ast syn::ExprReference) {
        let prior = self.mutating;
        self.mutating |= n.mutability.is_some();
        self.visit_expr(&n.expr);
        self.mutating = prior;
    }
    fn visit_expr_index(&mut self, n: &'ast syn::ExprIndex) {
        self.visit_expr(&n.expr);
        let prior = self.mutating;
        self.mutating = false;
        self.visit_expr(&n.index);
        self.mutating = prior;
    }
    fn visit_expr_method_call(&mut self, n: &'ast syn::ExprMethodCall) {
        let prior = self.mutating;
        let name = n.method.to_string();
        self.mutating |= name.ends_with("_mut")
            || matches!(
                name.as_str(),
                "push"
                    | "extend"
                    | "remove"
                    | "insert"
                    | "clear"
                    | "retain"
                    | "pop"
                    | "sort"
                    | "sort_by"
                    | "sort_by_key"
                    | "append"
                    | "drain"
            );
        self.visit_expr(&n.receiver);
        self.mutating = false;
        for arg in &n.args {
            self.visit_expr(arg);
        }
        self.mutating = prior;
    }
    fn visit_expr(&mut self, n: &'ast Expr) {
        match n {
            Expr::Index(_) => self.emit("index", n.span()),
            Expr::Cast(_) => self.emit("cast", n.span()),
            Expr::Binary(b)
                if matches!(
                    b.op,
                    syn::BinOp::Add(_)
                        | syn::BinOp::Sub(_)
                        | syn::BinOp::Mul(_)
                        | syn::BinOp::Div(_)
                        | syn::BinOp::Rem(_)
                        | syn::BinOp::Shl(_)
                        | syn::BinOp::Shr(_)
                        | syn::BinOp::AddAssign(_)
                        | syn::BinOp::SubAssign(_)
                        | syn::BinOp::MulAssign(_)
                        | syn::BinOp::DivAssign(_)
                        | syn::BinOp::RemAssign(_)
                        | syn::BinOp::ShlAssign(_)
                        | syn::BinOp::ShrAssign(_)
                ) =>
            {
                self.emit("arithmetic", n.span())
            }
            Expr::Unary(u) if matches!(u.op, syn::UnOp::Neg(_)) => self.emit("negation", n.span()),
            Expr::MethodCall(m) => {
                let method = m.method.to_string();
                let kind = match method.as_str() {
                    "unwrap" => Some("unwrap"),
                    "expect" => Some("expect"),
                    "sum" | "product" => Some("aggregate_arithmetic"),
                    "split_at" | "split_at_mut" | "truncate" | "remove" | "insert" | "drain"
                    | "replace_range" | "get_unchecked" | "get_unchecked_mut" => {
                        Some("bounds_method")
                    }
                    "duration_since" | "timestamp_nanos" => Some("time_method"),
                    _ => None,
                };
                if let Some(kind) = kind {
                    self.emit(kind, n.span());
                }
            }
            Expr::Call(c) => {
                if let Expr::Path(p) = &*c.func {
                    if let Some(part) = p.path.segments.last() {
                        if matches!(
                            part.ident.to_string().as_str(),
                            "from_utf8" | "from_utf8_unchecked"
                        ) {
                            self.emit("utf8_decode", n.span());
                        }
                    }
                }
            }
            _ => {}
        }
        visit::visit_expr(self, n);
    }
    fn visit_macro(&mut self, n: &'ast syn::Macro) {
        let name = n
            .path
            .segments
            .last()
            .map(|p| p.ident.to_string())
            .unwrap_or_default();
        if matches!(
            name.as_str(),
            "panic"
                | "unreachable"
                | "todo"
                | "unimplemented"
                | "assert"
                | "assert_eq"
                | "assert_ne"
                | "debug_assert"
                | "debug_assert_eq"
                | "debug_assert_ne"
        ) {
            self.emit(&format!("macro_{name}"), n.span());
        }
        if !self.macro_tokens(n.tokens.clone(), 0) {
            self.emit("opaque_macro", n.span());
        }
    }
}
fn walk(path: &Path, output: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(path) else {
        return;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            if !matches!(
                p.file_name().and_then(|s| s.to_str()),
                Some("tests" | "target")
            ) {
                walk(&p, output);
            }
        } else if p.extension().is_some_and(|s| s == "rs")
            && p.file_name().is_some_and(|s| s != "tests.rs")
        {
            output.push(p);
        }
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = PathBuf::from(std::env::args().nth(1).ok_or("workspace path required")?);
    let mut paths = vec![];
    for name in [
        "squad-protocol",
        "squad-store",
        "squad-agents",
        "squad-core",
        "squad-cli",
    ] {
        let base = root.join("crates").join(name);
        walk(&base.join("src"), &mut paths);
        walk(&base.join("examples"), &mut paths);
        let build = base.join("build.rs");
        if build.exists() {
            paths.push(build);
        }
    }
    paths.sort();
    let mut rows = vec![];
    let mut errors = vec![];
    let mut excluded = BTreeSet::new();
    let mut test_dirs = vec![];
    for path in &paths {
        let text = fs::read_to_string(path)?;
        if let Ok(file) = syn::parse_file(&text) {
            let dir = path.parent().ok_or("no parent")?;
            let name = path.file_name().and_then(|x| x.to_str()).unwrap_or("");
            let module_dir = if matches!(name, "lib.rs" | "main.rs" | "mod.rs") {
                dir.to_path_buf()
            } else {
                dir.join(path.file_stem().unwrap())
            };
            test_modules(
                &file.items,
                &module_dir,
                dir,
                tests(&file.attrs),
                &mut excluded,
                &mut test_dirs,
            );
        }
    }
    for path in paths {
        if excluded.contains(&path) || test_dirs.iter().any(|p| path.starts_with(p)) {
            continue;
        }
        let rel = path.strip_prefix(&root)?.to_string_lossy().into_owned();
        if rel.starts_with("crates/squad-tui/")
            || rel.starts_with("crates/squad-cli/src/wizard")
            || rel.starts_with("crates/squad-core/src/banner")
            || rel == "crates/squad-cli/src/output.rs"
        {
            continue;
        }
        let source = fs::read_to_string(&path)?;
        let file = match syn::parse_file(&source) {
            Ok(f) => f,
            Err(error) => {
                errors.push(json!({"file":rel,"error":error.to_string()}));
                continue;
            }
        };
        if tests(&file.attrs) {
            continue;
        }
        let phase = if rel.contains("/examples/") {
            "example"
        } else if rel.ends_with("/build.rs") {
            "build"
        } else {
            "runtime"
        };
        let mut audit = Audit {
            source: &source,
            file: &rel,
            phase,
            mutating: false,
            scopes: vec![],
            rows: vec![],
            seen: BTreeSet::new(),
        };
        audit.visit_file(&file);
        rows.extend(audit.rows);
    }
    println!(
        "{}",
        serde_json::to_string_pretty(
            &json!({"scope":"AST candidates from owned non-test Rust source; wizard, CLI drawing output, banner renderer and TUI omitted; opaque macros require individual review; expression categories include non-failing maps and widening casts","errors":errors,"sites":rows})
        )?
    );
    Ok(())
}
