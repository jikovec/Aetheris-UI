#![forbid(unsafe_code)]

use percent_encoding::percent_decode_str;
use pulldown_cmark::{Event, Parser, Tag};
use saphyr::{LoadableYamlNode, Yaml};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use walkdir::WalkDir;

type Result<T> = std::result::Result<T, String>;

const SKILLS: &[&str] = &[
    "build",
    "investigate",
    "research",
    "verify",
    "review",
    "fix",
    "release",
    "deploy",
    "publish",
    "push",
    "pull",
];
const CONTRACTS: &[&str] = &[
    "core",
    "authorization",
    "verification",
    "git-github",
    "deployment",
    "handoff",
    "memory",
    "scopes",
];
const PROVIDERS: &[&str] = &[".agents/skills", ".claude/skills"];
const PROJECT_ID: &str = "github:jikovec/Aetheris-UI";

fn require(condition: bool, message: impl Into<String>) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(message.into())
    }
}

fn read(root: &Path, path: &Path) -> Result<String> {
    let resolved = path
        .canonicalize()
        .map_err(|error| format!("{}: {error}", path.display()))?;
    require(
        resolved.starts_with(root),
        format!("{}: file escapes repository", path.display()),
    )?;
    fs::read_to_string(resolved)
        .map(|text| text.replace("\r\n", "\n").replace('\r', "\n"))
        .map_err(|error| format!("{}: {error}", path.display()))
}

fn check_yaml(node: &Yaml<'_>) -> Result<()> {
    match node {
        Yaml::Mapping(fields) => {
            for (key, value) in fields {
                require(key.as_str().is_some(), "expected a string YAML key")?;
                check_yaml(value)?;
            }
        }
        Yaml::Sequence(values) => {
            for value in values {
                check_yaml(value)?;
            }
        }
        Yaml::BadValue | Yaml::Tagged(..) | Yaml::Alias(_) => {
            return Err("unsupported or invalid YAML value".into());
        }
        _ => {}
    }
    Ok(())
}

fn yaml<'a>(text: &'a str, path: &Path) -> Result<Yaml<'a>> {
    let parse = || {
        let docs = Yaml::load_from_str(text).map_err(|error| error.to_string())?;
        let [doc] = <[_; 1]>::try_from(docs).map_err(|_| "expected one YAML document")?;
        check_yaml(&doc)?;
        Ok::<_, String>(doc)
    };
    parse().map_err(|error| format!("{}: {error}", path.display()))
}

fn yaml_fields<'a, 'input>(node: &'a Yaml<'input>) -> Result<&'a saphyr::Mapping<'input>> {
    node.as_mapping()
        .ok_or_else(|| "expected a YAML mapping".into())
}

fn yaml_field_names<'a>(node: &'a Yaml<'_>) -> Result<BTreeSet<&'a str>> {
    Ok(yaml_fields(node)?.keys().filter_map(Yaml::as_str).collect())
}

fn json(text: &str, path: &Path) -> Result<Value> {
    serde_json::from_str(text).map_err(|error| format!("{}: {error}", path.display()))
}

fn json_object(value: &Value) -> Result<&serde_json::Map<String, Value>> {
    value
        .as_object()
        .ok_or_else(|| "expected a JSON object".into())
}

fn json_list(value: &Value) -> Result<&[Value]> {
    value
        .as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| "expected a JSON array".into())
}

fn check_path(root: &Path, path: Option<&str>, source: &str) -> Result<()> {
    let path = path
        .filter(|path| !path.is_empty())
        .ok_or_else(|| format!("{source}: expected a path string"))?;
    require(
        Path::new(path).is_relative()
            && root
                .join(path)
                .canonicalize()
                .is_ok_and(|path| path.starts_with(root)),
        format!("{source}: broken or escaping path: {path}"),
    )
}

fn project_metadata(root: &Path) -> Result<()> {
    let path = root.join(".agent/project.yaml");
    let text = read(root, &path)?;
    let data = yaml(&text, &path)?;
    require(
        yaml_field_names(&data)?
            == BTreeSet::from([
                "schema_version",
                "project",
                "repository",
                "organization",
                "ownership",
                "agent",
                "environment",
                "integrations",
                "workflows",
                "mind_seed",
            ]),
        "unexpected project metadata fields",
    )?;
    require(
        data["schema_version"].as_integer() == Some(1),
        "unsupported project schema",
    )?;
    for (field, expected) in [
        (
            "project",
            "{id: 'github:jikovec/Aetheris-UI', name: Aetheris UI, type: documentation}",
        ),
        (
            "repository",
            "{host: github, owner: jikovec, name: Aetheris-UI, default_branch: main, canonical_remote: origin}",
        ),
        ("organization", "{id: null, name: null}"),
        ("ownership", "{class: user-owned}"),
        ("mind_seed", "{enabled: false, binding: null}"),
    ] {
        let actual = yaml_fields(&data[field])?;
        let expected = yaml(expected, &path)?;
        let expected = yaml_fields(&expected)?;
        require(
            actual.len() == expected.len()
                && expected
                    .iter()
                    .all(|(key, value)| actual.get(key) == Some(value)),
            format!("project metadata {field} drift"),
        )?;
    }
    require(
        !root.join(".mind-seed").exists(),
        "unexpected Mind-Seed files while binding is disabled",
    )?;
    let environment = &data["environment"];
    require(
        environment["primary_runtime"].is_null() && environment["package_manager"].is_null(),
        "app runtime must come from actual manifests",
    )?;
    let source_files = environment["source_files"]
        .as_sequence()
        .ok_or("expected metadata source_files list")?;
    for node in yaml_fields(&data["agent"])?
        .values()
        .chain([
            &data["integrations"]["directory"],
            &data["workflows"]["directory"],
        ])
        .chain(source_files)
    {
        check_path(root, node.as_str(), ".agent/project.yaml")?;
    }
    Ok(())
}

fn skill_paths(directory: &Path, recursive: bool) -> Result<Vec<PathBuf>> {
    WalkDir::new(directory)
        .min_depth(1)
        .max_depth(if recursive { usize::MAX } else { 2 })
        .sort_by_file_name()
        .into_iter()
        .filter_map(|entry| match entry {
            Ok(entry)
                if entry.path().is_file()
                    && entry.file_name() == "SKILL.md"
                    && (recursive || entry.depth() == 2) =>
            {
                Some(Ok(entry.into_path()))
            }
            Ok(_) => None,
            Err(error) => Some(Err(error.to_string())),
        })
        .collect()
}

fn directory_name(path: &Path) -> &str {
    path.parent()
        .and_then(Path::file_name)
        .and_then(OsStr::to_str)
        .unwrap_or_default()
}

fn frontmatter<'a>(text: &'a str, path: &Path, gated: bool) -> Result<(String, &'a str)> {
    let (header, body) = text
        .strip_prefix("---\n")
        .and_then(|text| text.split_once("\n---\n"))
        .ok_or_else(|| format!("{}: missing YAML frontmatter", path.display()))?;
    let data = yaml(header, path)?;
    let mut fields = BTreeSet::from(["name", "description"]);
    if gated {
        fields.insert("disable-model-invocation");
        require(
            data["disable-model-invocation"].as_bool() == Some(true),
            format!(
                "{}: Claude adapter must set disable-model-invocation: true",
                path.display()
            ),
        )?;
    }
    require(
        yaml_field_names(&data)? == fields,
        format!("{}: unexpected frontmatter fields", path.display()),
    )?;
    let name = data["name"].as_str().unwrap_or_default();
    require(
        !name.is_empty()
            && name == directory_name(path)
            && name.split('-').all(|segment| {
                !segment.is_empty()
                    && segment
                        .bytes()
                        .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
            }),
        format!(
            "{}: invalid skill name or directory mismatch",
            path.display()
        ),
    )?;
    let description = data["description"]
        .as_str()
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| format!("{}: missing description", path.display()))?;
    Ok((description.into(), body))
}

fn skills(root: &Path) -> Result<usize> {
    let mut canonical = BTreeMap::new();
    let mut descriptions = BTreeSet::new();
    for path in skill_paths(&root.join("skills"), true)? {
        let (description, _) = frontmatter(&read(root, &path)?, &path, false)?;
        let name = directory_name(&path).to_owned();
        require(
            descriptions.insert(description.clone()),
            format!("duplicate skill description: {name}"),
        )?;
        let previous = canonical.insert(name.clone(), (path, description));
        require(
            previous.is_none(),
            format!("canonical skill collision: {name}"),
        )?;
    }
    for provider in PROVIDERS {
        let paths = skill_paths(&root.join(provider), false)?;
        let actual = paths
            .iter()
            .map(|path| directory_name(path))
            .collect::<BTreeSet<_>>();
        require(
            actual.into_iter().eq(canonical.keys().map(String::as_str)),
            format!("{provider}: adapter coverage differs"),
        )?;
        for path in paths {
            let name = directory_name(&path);
            let gated =
                *provider == ".claude/skills" && matches!(name, "release" | "deploy" | "publish");
            let (target, expected) = &canonical[name];
            let text = read(root, &path)?;
            let (description, body) = frontmatter(&text, &path, gated)?;
            require(
                &description == expected,
                format!("{}: frontmatter drift", path.display()),
            )?;
            let relative = target
                .strip_prefix(root)
                .expect("skill scan is rooted inside repository");
            let relative = relative
                .components()
                .map(|part| part.as_os_str().to_string_lossy())
                .collect::<Vec<_>>()
                .join("/");
            let expected_body = format!(
                "\nRead and follow the canonical workflow at [{relative}](../../../{relative}) before acting.\n\
                 Also follow repository-root `AGENTS.md` and applicable scoped instructions.\n\
                 This adapter provides discovery only; canonical workflow policy stays in that file.\n"
            );
            require(
                body == expected_body,
                format!(
                    "{}: adapter differs from thin pointer contract",
                    path.display()
                ),
            )?;
        }
    }
    require(
        skill_paths(&root.join(".codex/skills"), true)?.is_empty(),
        "duplicate Codex native adapter surface",
    )?;
    require(
        read(root, &root.join("CLAUDE.md"))?
            .lines()
            .any(|line| line == "@AGENTS.md"),
        "missing Claude policy import",
    )?;
    let routing = read(root, &root.join(".agent/evals/skill-routing.md"))?;
    for name in canonical.keys() {
        let prefix = format!("| {name} |");
        let mut rows = routing.lines().filter(|line| line.starts_with(&prefix));
        require(
            rows.next().is_some_and(|row| row.split('|').count() == 8) && rows.next().is_none(),
            format!("{name}: routing requires one row with 3 positives and 2 counterexamples"),
        )?;
    }
    Ok(canonical.len())
}

fn index(root: &Path) -> Result<()> {
    let path = root.join("docs/agent-index.json");
    let data = json(&read(root, &path)?, &path)?;
    let toolkit = &data["agentToolkit"];
    require(
        toolkit["projectId"] == PROJECT_ID,
        "machine index identity drift",
    )?;
    require(
        toolkit["mindSeedEnabled"] == false,
        "machine index Mind-Seed drift",
    )?;
    let contracts = json_list(&toolkit["contracts"])?;
    require(
        contracts.len() == CONTRACTS.len()
            && contracts
                .iter()
                .filter_map(Value::as_str)
                .collect::<BTreeSet<_>>()
                == CONTRACTS.iter().copied().collect(),
        "machine index contract drift",
    )?;
    for value in json_object(&data["importantPaths"])?
        .values()
        .chain(json_list(&data["docsEntryPoints"])?)
        .chain(json_list(&data["toolingAreas"])?)
    {
        check_path(root, value.as_str(), "docs/agent-index.json")?;
    }
    Ok(())
}

fn local_link(target: &str) -> Option<&str> {
    if target.starts_with('#') || target.starts_with("//") {
        return None;
    }
    let path = target.split(['?', '#']).next().unwrap_or_default();
    if let Some((scheme, _)) = path.split_once(':')
        && scheme
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_alphabetic)
        && scheme
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'-' | b'.'))
    {
        return None;
    }
    Some(path)
}

fn check_file(root: &Path, path: &Path) -> Result<usize> {
    let text = read(root, path)?;
    let rel = path
        .strip_prefix(root)
        .expect("file scan is rooted inside repository")
        .display();
    require(
        text.ends_with('\n'),
        format!("{rel}: missing final newline"),
    )?;
    for (number, line) in text.lines().enumerate() {
        let start = line.trim_start();
        require(
            !(start.starts_with("<<<<<<< ")
                || start.trim_end() == "======="
                || start.starts_with(">>>>>>> ")),
            format!("{rel}:{}: conflict marker", number + 1),
        )?;
        require(
            !line.ends_with([' ', '\t']),
            format!("{rel}:{}: trailing whitespace", number + 1),
        )?;
    }
    let mut links = 0;
    match path.extension().and_then(OsStr::to_str) {
        Some("yaml" | "yml") => {
            yaml(&text, path)?;
        }
        Some("json") => {
            json(&text, path)?;
        }
        Some("md") => {
            for event in Parser::new(&text) {
                if let Event::Start(Tag::Link { dest_url, .. }) = event
                    && let Some(target) = local_link(&dest_url)
                {
                    let decoded = percent_decode_str(target).decode_utf8_lossy();
                    let parent = path.parent().expect("scanned file has a parent");
                    require(
                        parent
                            .join(decoded.as_ref())
                            .canonicalize()
                            .is_ok_and(|target| target.starts_with(root)),
                        format!("{rel}: broken or escaping link: {dest_url}"),
                    )?;
                    links += 1;
                }
            }
        }
        _ => {}
    }
    Ok(links)
}

fn validate(root: &Path) -> Result<()> {
    let root = root
        .canonicalize()
        .map_err(|error| format!("{}: {error}", root.display()))?;
    let required = [
        "AGENTS.md",
        "CLAUDE.md",
        ".agent/README.md",
        ".agent/project.yaml",
        ".agent/integrations/README.md",
        ".agent/workflows/README.md",
        ".agent/hooks/README.md",
        ".agent/evals/skill-routing.md",
        ".codex/skills/README.md",
        "docs/agent-index.json",
    ];
    for path in required
        .into_iter()
        .map(String::from)
        .chain(
            CONTRACTS
                .iter()
                .map(|name| format!(".agent/contracts/{name}.md")),
        )
        .chain(SKILLS.iter().map(|name| format!("skills/{name}/SKILL.md")))
    {
        require(
            root.join(&path).is_file(),
            format!("missing required file: {path}"),
        )?;
    }
    project_metadata(&root)?;
    let canonical = skills(&root)?;
    index(&root)?;

    let mut files = BTreeSet::new();
    let cargo_output = root.join(".agent/hooks/toolkit/target");
    for directory in [
        ".agent",
        ".agents/skills",
        ".codex/skills",
        ".claude/skills",
        ".github",
        "skills",
        "docs",
        "reports",
        "handoffs",
        "DOCUMENTATION",
        "",
    ] {
        let start = root.join(directory);
        if !start.exists() {
            continue;
        }
        let max_depth = if directory.is_empty() { 1 } else { usize::MAX };
        for entry in WalkDir::new(&start)
            .min_depth(1)
            .max_depth(max_depth)
            .into_iter()
            .filter_entry(|entry| entry.path() != cargo_output)
        {
            let entry = entry.map_err(|error| error.to_string())?;
            let extension = entry.path().extension().and_then(OsStr::to_str);
            if (directory.is_empty() && extension == Some("md")
                || !directory.is_empty()
                    && matches!(
                        extension,
                        Some("md" | "yaml" | "yml" | "json" | "rs" | "toml")
                    ))
                && entry.path().is_file()
            {
                files.insert(entry.into_path());
            }
        }
    }
    let mut links = 0;
    for path in &files {
        links += check_file(&root, path)?;
    }
    println!(
        "PASS: {canonical} canonical skills, {} native adapters, {} files, {links} local links; identity/index/routing structure consistent.",
        canonical * PROVIDERS.len(),
        files.len(),
    );
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let root = match args.as_slice() {
        [] => Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.."),
        [help] if help == "-h" || help == "--help" => {
            println!("Validate toolkit structure. Usage: aetheris-toolkit-validator [--root PATH]");
            return ExitCode::SUCCESS;
        }
        [flag, path] if flag == "--root" => PathBuf::from(path),
        _ => {
            eprintln!("Usage: aetheris-toolkit-validator [--root PATH]");
            return ExitCode::from(2);
        }
    };
    match validate(&root) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("FAIL: {error}");
            ExitCode::FAILURE
        }
    }
}
