//! A skill can carry language overlays in `languages/`. These tests check, as an
//! MCP client sees it, that each overlay is served and that a skill without
//! overlays is unaffected.

mod support;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

const SKILL: &str = "source-layout";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn body(skill_md: &str) -> &str {
    let (_, body) = skill_md
        .strip_prefix("---\n")
        .and_then(|rest| rest.split_once("\n---\n"))
        .expect("frontmatter");
    body.trim_start_matches('\n')
}

fn base() -> String {
    let path = root()
        .join("skills/repository")
        .join(SKILL)
        .join("SKILL.md");
    body(&fs::read_to_string(path).unwrap()).to_owned()
}

/// Each overlay file by language, read from `skill_dir`.
fn overlays_in(skill_dir: impl AsRef<Path>) -> BTreeMap<String, String> {
    let overlays: BTreeMap<String, String> = fs::read_dir(root().join(skill_dir).join("languages"))
        .unwrap()
        .map(|entry| {
            let path = entry.unwrap().path();
            let language = path.file_stem().unwrap().to_str().unwrap().to_owned();
            (language, fs::read_to_string(&path).unwrap())
        })
        .collect();
    assert!(!overlays.is_empty());
    overlays
}

fn overlays() -> BTreeMap<String, String> {
    overlays_in("skills/repository/source-layout")
}

/// Calls `name` once per element of `arguments`, returning each response's text
/// and whether it is an error.
fn call(name: &str, arguments: &[Value]) -> Vec<(String, bool)> {
    let calls: Vec<_> = arguments
        .iter()
        .map(|arguments| {
            let params = json!({"name": name, "arguments": arguments});
            ("tools/call", params)
        })
        .collect();
    support::requests(&calls)
        .iter()
        .map(|result| {
            let content = result["content"].as_array().unwrap();
            assert_eq!(content.len(), 1, "{result}");
            (
                content[0]["text"].as_str().unwrap().to_owned(),
                result["isError"] == true,
            )
        })
        .collect()
}

#[test]
fn without_a_language_the_base_is_returned() {
    for response in call(SKILL, &[json!({}), json!({"language": null})]) {
        assert_eq!(response, (base(), false));
    }
}

#[test]
fn every_overlay_reaches_an_mcp_client_after_the_base() {
    for (language, overlay) in overlays() {
        let expected = format!("{}\n\n{overlay}", base().trim_end());
        let arguments = [
            json!({"language": language}),
            json!({"language": language.to_uppercase()}),
        ];
        for response in call(SKILL, &arguments) {
            assert_eq!(response, (expected.clone(), false), "{language}");
        }
    }
}

#[test]
fn a_bad_argument_is_an_error_that_lists_the_overlays() {
    let arguments = [
        // An underscore is not allowed in an overlay's name, so this one can
        // never exist.
        (
            json!({"language": "no_such"}),
            "unknown language \"no_such\"",
        ),
        (json!({"language": ""}), "unknown language \"\""),
        (json!({"language": ["rust"]}), "language must be a string"),
        (json!({"lang": "rust"}), "unexpected argument \"lang\""),
    ];
    let calls: Vec<Value> = arguments.iter().map(|(call, _)| call.clone()).collect();
    for ((text, is_error), (arguments, expected)) in call(SKILL, &calls).iter().zip(&arguments) {
        assert!(is_error, "{arguments} was accepted");
        assert!(text.contains(expected), "{arguments}: {text}");
        for language in overlays().keys() {
            assert!(text.contains(language), "{arguments}: {text}");
        }
    }
}

#[test]
fn the_schema_names_every_overlay_and_only_skills_with_overlays_take_input() {
    let empty = json!({"type": "object", "properties": {}, "additionalProperties": false});
    let tools = support::listed_tools();
    let mut plain = 0;
    for cluster in ["repository", "vault", "catalog"] {
        for entry in fs::read_dir(root().join("skills").join(cluster)).unwrap() {
            let dir = entry.unwrap().path();
            if !dir.join("SKILL.md").is_file() {
                continue;
            }
            let name = dir.file_name().unwrap().to_str().unwrap().to_owned();
            let schema = &tools
                .iter()
                .find(|tool| tool["name"] == name.as_str())
                .unwrap_or_else(|| panic!("{name} is not listed"))["inputSchema"];
            if !dir.join("languages").is_dir() {
                plain += 1;
                assert_eq!(schema, &empty, "{name}");
                // Arguments to a skill without overlays are ignored.
                let text = fs::read_to_string(dir.join("SKILL.md")).unwrap();
                let expected = (body(&text).to_owned(), false);
                for response in call(&name, &[json!({}), json!({"language": "rust"})]) {
                    assert_eq!(response, expected, "{name}");
                }
                continue;
            }
            assert_eq!(schema["additionalProperties"], false);
            assert!(schema.get("required").is_none());
            let language = &schema["properties"]["language"];
            assert_eq!(language["type"], "string");
            // An `enum` would let a client reject an unknown language before the
            // server can say what to do instead.
            assert!(language.get("enum").is_none());
            for overlay in overlays_in(&dir).keys() {
                let description = language["description"].as_str().unwrap();
                assert!(description.contains(overlay.as_str()), "{description}");
            }
        }
    }
    assert!(plain > 0);
}

#[test]
fn the_old_name_points_to_the_new_skill_and_is_not_listed() {
    let [(text, is_error)] = &call("rust-source-layout", &[json!({})])[..] else {
        panic!("one response expected");
    };
    assert!(is_error);
    assert!(
        text.contains("call source-layout with language \"rust\""),
        "{text}"
    );
    assert!(support::listed_tools()
        .iter()
        .all(|tool| tool["name"] != "rust-source-layout"));
}

#[test]
fn every_overlay_is_readable_through_the_plugin() {
    assert_eq!(overlays_in("plugins/iop/skills/source-layout"), overlays());
}

/// The base lists the points a language fills in as the bold first cell of each
/// row in one table; an overlay answers each under a heading of the same name.
#[test]
fn every_overlay_fills_in_every_point_the_base_names() {
    let base = base();
    let points: Vec<&str> = base
        .lines()
        .filter_map(|line| line.strip_prefix("| **"))
        .filter_map(|line| line.split_once("** |"))
        .map(|(point, _)| point)
        .collect();
    assert!(points.len() > 1, "{points:?}");
    for (language, overlay) in overlays() {
        for point in &points {
            assert!(
                overlay.lines().any(|line| line == format!("## {point}")),
                "{language} has no `## {point}` section"
            );
        }
    }
}
