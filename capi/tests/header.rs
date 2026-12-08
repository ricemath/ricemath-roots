//! Compare the hand-written header with production C exports, including macro exports.

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    type Names = BTreeSet<String>;
    const HEADER: &str = include_str!("../include/ricemath_roots.h");

    #[test]
    fn current_header_matches_exports() {
        // Given production exports, when the current header is checked, then both sets match.
        assert_eq!(compare_header(HEADER), Ok(()));
    }

    #[test]
    fn removed_declaration_is_reported() {
        // Given a header copy, when one declaration is removed, then the diff names it.
        let declaration = "const char *rm_roots_version(void);";
        assert!(HEADER.contains(declaration));
        let edited = HEADER.replacen(declaration, "", 1);
        assert_eq!(
            compare_header(&edited),
            Err("missing from header: rm_roots_version\nheader-only declarations: ".into())
        );
    }

    fn compare_header(header: &str) -> Result<(), String> {
        let exports = source_exports(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"));
        let declarations = header_declarations(header);
        assert!(!exports.is_empty(), "no Rust exports found");
        if exports == declarations {
            Ok(())
        } else {
            Err(format!(
                "missing from header: {}\nheader-only declarations: {}",
                exports
                    .difference(&declarations)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(", "),
                declarations
                    .difference(&exports)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(", ")
            ))
        }
    }

    fn source_exports(directory: &std::path::Path) -> Names {
        let mut exports = Names::new();
        for entry in std::fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                exports.extend(source_exports(&path));
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                // This feature-only module explicitly documents that its callbacks
                // are binding-test support, outside the public C API and header.
                if path.file_name().is_some_and(|name| name == "catalog.rs") {
                    continue;
                }
                exports.extend(rust_exports(&std::fs::read_to_string(&path).unwrap()));
            }
        }
        exports
    }

    // Tokenize only the syntax needed here, retaining strings as single tokens so that
    // comments, documentation and string contents cannot masquerade as declarations.
    fn tokens(text: &str) -> Vec<String> {
        let mut chars = text.chars().peekable();
        let mut result = Vec::new();
        while let Some(c) = chars.next() {
            match (c, chars.peek().copied()) {
                ('/', Some('/')) => {
                    for c in chars.by_ref() {
                        if c == '\n' {
                            break;
                        }
                    }
                }
                ('/', Some('*')) => {
                    chars.next();
                    let mut depth = 1;
                    while let Some(c) = chars.next() {
                        match (c, chars.peek().copied()) {
                            ('/', Some('*')) => {
                                chars.next();
                                depth += 1;
                            }
                            ('*', Some('/')) => {
                                chars.next();
                                depth -= 1;
                            }
                            _ => {}
                        }
                        if depth == 0 {
                            break;
                        }
                    }
                    assert_eq!(depth, 0, "unterminated comment");
                }
                ('"', _) => {
                    let mut token = String::from("\"");
                    while let Some(c) = chars.next() {
                        token.push(c);
                        if c == '\\' {
                            token.push(chars.next().unwrap());
                        } else if c == '"' {
                            break;
                        }
                    }
                    result.push(token);
                }
                _ if c.is_ascii_alphabetic() || c == '_' => {
                    let mut token = String::from(c);
                    while chars
                        .peek()
                        .is_some_and(|c| c.is_ascii_alphanumeric() || *c == '_')
                    {
                        token.push(chars.next().unwrap());
                    }
                    result.push(token);
                }
                _ if !c.is_whitespace() => result.push(c.to_string()),
                _ => {}
            }
        }
        result
    }

    fn closing(tokens: &[String], start: usize, open: &str, close: &str) -> usize {
        assert_eq!(tokens[start], open);
        let mut depth = 0;
        for (i, token) in tokens.iter().enumerate().skip(start) {
            if token == open {
                depth += 1;
            }
            if token == close {
                depth -= 1;
            }
            if depth == 0 {
                return i;
            }
        }
        panic!("unclosed {open}");
    }

    fn function_names(tokens: &[String]) -> Names {
        let mut result = Names::new();
        for (i, token) in tokens.iter().enumerate() {
            if token != "pub" {
                continue;
            }
            let mut tail = &tokens[i + 1..];
            if tail.first().is_some_and(|t| t == "unsafe") {
                tail = &tail[1..];
            }
            if tail.starts_with(&["extern".into(), "\"C\"".into(), "fn".into()]) {
                let name = &tail[3];
                if name == "$" {
                    result.insert(format!("${}", tail[4]));
                } else {
                    result.insert(name.clone());
                }
            }
        }
        result
    }

    #[derive(Debug)]
    struct ExportMacro {
        parameters: Vec<String>,
        repeat_from: Option<usize>,
        functions: Names,
    }

    // These macros use positional identifier/type arguments and an optional trailing
    // repetition. Fail on unsupported arguments rather than silently skipping exports.
    fn export_macro(body: &[String]) -> ExportMacro {
        let end = closing(body, 0, "(", ")");
        let pattern = &body[..end];
        let mut parameters = Vec::new();
        let mut repeat_from = None;
        for (i, token) in pattern.iter().enumerate() {
            if token != "$" {
                continue;
            }
            if pattern[i + 1] == "(" {
                repeat_from = Some(parameters.len());
            } else {
                assert_eq!(pattern[i + 2], ":");
                parameters.push(pattern[i + 1].clone());
            }
        }
        ExportMacro {
            parameters,
            repeat_from,
            functions: function_names(&body[end + 1..]),
        }
    }

    fn rust_exports(source: &str) -> Names {
        // catalog.rs is feature-gated binding-test support, explicitly outside the C API.
        let source = tokens(source);
        let mut production = Vec::new();
        let mut macros = BTreeMap::new();
        let mut i = 0;
        while i < source.len() {
            // The remaining source is the unit-test module, not library exports.
            if source[i..].starts_with(&tokens("#[cfg(test)]")) {
                break;
            }
            if source[i] == "macro_rules" {
                let name = source[i + 2].clone();
                let end = closing(&source, i + 3, "{", "}");
                let body = &source[i + 4..end];
                if !function_names(body).is_empty() {
                    macros.insert(name, export_macro(body));
                }
                i = end + 1;
            } else {
                production.push(source[i].clone());
                i += 1;
            }
        }
        let mut result = function_names(&production);
        for (i, token) in production.iter().enumerate() {
            let Some(definition) = macros.get(token) else {
                continue;
            };
            assert_eq!(production[i + 1], "!");
            let end = closing(&production, i + 2, "(", ")");
            let arguments: Vec<_> = production[i + 3..end]
                .iter()
                .filter(|t| !matches!(t.as_str(), "," | ";" | "=" | ">"))
                .collect();
            let mut parameter = 0;
            for argument in arguments {
                assert!(
                    argument
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '_')
                );
                let variable = format!("${}", definition.parameters[parameter]);
                if definition.functions.contains(&variable) {
                    result.insert(argument.clone());
                }
                parameter += 1;
                if parameter == definition.parameters.len() {
                    parameter = definition.repeat_from.unwrap_or(parameter);
                }
            }
            assert!(
                parameter == definition.parameters.len()
                    || definition.repeat_from == Some(parameter)
            );
        }
        result
    }

    fn header_declarations(header: &str) -> Names {
        let tokens = tokens(header);
        tokens
            .split(|token| token == ";")
            .filter(|statement| !statement.iter().any(|token| token == "typedef"))
            .flat_map(|statement| statement.windows(2))
            .filter(|pair| {
                pair[0]
                    .chars()
                    .next()
                    .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
                    && pair[1] == "("
            })
            .map(|pair| pair[0].clone())
            .collect()
    }

    #[test]
    fn extra_declaration_is_reported() {
        // Given an extra declaration, when checked, then the diff reports the header-only name.
        let edited = format!("{HEADER}\nvoid extra_function(void);");
        assert_eq!(
            compare_header(&edited),
            Err("missing from header: \nheader-only declarations: extra_function".into())
        );
    }

    #[test]
    fn scanners_distinguish_functions_from_comments_callbacks_and_macro_arguments() {
        // Given mixed syntax, when names are extracted, then only public C functions count.
        let source = r#"
        // pub extern "C" fn rm_roots_comment() {}
        /* nested /* pub extern "C" fn rm_roots_nested() {} */ comment */
        const TEXT: &str = "pub extern \"C\" fn rm_roots_string() {}";
        pub type Callback = unsafe extern "C" fn();
        extern "C" fn rm_roots_private() {}
        pub fn rm_roots_rust() {}
        pub extern "C" fn rm_roots_direct() {}
        macro_rules! wrappers {
            ($t:ty; $($name:ident, $helper:ident),+) => {$(
                pub unsafe extern "C" fn $name() { $helper(); }
            )+};
        }
        wrappers!(f64; rm_roots_first, rm_roots_helper, rm_roots_second, other_helper);
        #[cfg(test)]
        mod tests { pub extern "C" fn rm_roots_test() {} }
    "#;
        let expected: Names = ["rm_roots_direct", "rm_roots_first", "rm_roots_second"]
            .into_iter()
            .map(String::from)
            .collect();
        assert_eq!(rust_exports(source), expected);
        let header = r"
        /* void rm_roots_comment(void); */
        typedef double (*rm_roots_callback)(double);
        const char *rm_roots_direct(void);
        int rm_roots_first(
            rm_roots_callback f);
        int rm_roots_second(void);
    ";
        assert_eq!(header_declarations(header), expected);
    }
}
