use regex::Regex;
use std::sync::LazyLock;
static SECRET: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?ix)(-----BEGIN\s(?:[\w-]+\s)*PRIVATE\sKEY|(?:sk[-_]|gh[pousr]_|github_pat_|glpat-|xox[baprs]-|AIza|AKIA|ASIA|npm_|hf_|AQ\.)[\w.-]{14,}|eyJ[\w-]{6,}\.[\w-]{6,}\.[\w-]{6,}|bearer\s+\S{8,}|(?:password|passwd|secret|access[_-]?token|api[_-]?key|пароль)\W{1,6}\S{4,})").unwrap()
});
pub fn sensitive(s: &str) -> bool {
    SECRET.is_match(s)
}
pub fn excluded(app: &str, custom: &str) -> bool {
    let app = app.to_lowercase();
    [
        "bitwarden",
        "1password",
        "keepass",
        "lastpass",
        "dashlane",
        "nordpass",
        "protonpass",
        "enpass",
        "roboform",
    ]
    .iter()
    .any(|a| app.contains(a))
        || custom
            .split([',', ';', '\n'])
            .map(|s| s.trim().to_lowercase())
            .any(|s| !s.is_empty() && s.trim_end_matches(".exe") == app.trim_end_matches(".exe"))
}
