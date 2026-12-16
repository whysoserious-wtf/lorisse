//! A folder of apps: the home, each app's view and data, the script a view
//! includes to talk, and each app's sentences and sounds, held to its own view.

use super::declaration::Found;
use super::files;
use crate::http::{Reply, Request};
use crate::server::{self, escape, not_found, printable, route_path, Door, Talk};
use std::path::{Path, PathBuf};

const TALK_SCRIPT: &str = include_str!("talk.js");
const TALK_STYLE: &str = include_str!("talk.css");
const HOME_STYLE: &str = "body { font: 19px/1.5 system-ui, -apple-system, \"Segoe UI\", Roboto, sans-serif; \
     max-width: 46rem; margin: 0 auto; padding: 1rem; } a { color: inherit; } li { margin: .4rem 0; }";
/// The home's and every view's: the program's own address, inline code, and
/// `data:` and `blob:` for pictures and fonts; nothing else.
pub const VIEW_POLICY: &str = "default-src 'self'; script-src 'self' 'unsafe-inline'; \
     style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; font-src 'self' data: blob:; \
     connect-src 'self'; object-src 'none'; base-uri 'self'; form-action 'self'; frame-ancestors 'none'";
const NOT_FROM_THE_VIEW: &str = "Refused: this request does not come from this app's own page.";

struct App {
    name: String,
    folder: PathBuf,
    talk: Talk,
}

/// What the root answers: the plain list, or the way to the app named the home.
enum Root {
    List(String),
    App(String),
}

pub struct Site {
    door: Door,
    root: Root,
    /// `/_lorisse/apps.json`: each app served, its name and its title.
    list: String,
    apps: Vec<App>,
}

/// A home named at the start must be an app served; else the line to print before stopping.
pub fn check_home(home: &str, found: &[Found]) -> Result<(), String> {
    let mut why = String::new();
    for one in found {
        match one {
            Found::Served(app) if app.name == home => return Ok(()),
            Found::LeftOut { name, why: reason } if name == home => why = format!(" (left out: {reason})"),
            _ => {}
        }
    }
    Err(format!("lorisse-page: --home names {}, which is not an app served from this folder{why}", printable(home)))
}

impl Site {
    /// The apps found, each said in one printed line: served, or left out and why.
    pub fn new(door: Door, title: &str, home: Option<String>, found: Vec<Found>) -> Site {
        let mut apps = Vec::new();
        let mut listed = Vec::new();
        for one in found {
            match one {
                Found::Served(app) => {
                    server::print_line(&format!("app {} served at /{}/", app.name, app.name));
                    let hear = if app.ask.is_some() { app.hear } else { None };
                    let talk = Talk::new(app.ask, app.seconds, hear, app.hear_seconds);
                    listed.push((app.name.clone(), app.title));
                    apps.push(App { name: app.name, folder: app.folder, talk });
                }
                Found::LeftOut { name, why } => {
                    server::print_line(&format!("app {} left out: {why}", printable(&name)));
                }
            }
        }
        let root = match home {
            Some(name) => Root::App(name),
            None => Root::List(list_page(title, &listed)),
        };
        Site { door, root, list: apps_json(&listed), apps }
    }

    pub fn takes_a_sound(&self, request: &Request) -> bool {
        let path = route_path(request);
        let name = path.strip_prefix('/').and_then(|p| p.strip_suffix("/hear")).unwrap_or("");
        request.method == "POST" && self.apps.iter().any(|a| a.name == name && a.talk.hear.is_some())
    }

    pub fn route(&self, request: &Request) -> Reply {
        let method = request.method.as_str();
        let path = route_path(request);
        if method == "GET" && !self.door.served_under_its_name(request) {
            return not_found();
        }
        match (method, path) {
            ("GET", "/") => return self.root(),
            ("GET", "/_lorisse/apps.json") => return shown("application/json", self.list.as_bytes().to_vec()),
            ("GET", "/_lorisse/talk.js") => return shown("text/javascript; charset=utf-8", TALK_SCRIPT.into()),
            ("GET", "/_lorisse/talk.css") => return shown("text/css; charset=utf-8", TALK_STYLE.into()),
            _ => {}
        }
        let Some((name, rest)) = path.strip_prefix('/').and_then(|p| p.split_once('/')) else {
            return not_found();
        };
        let Some(app) = self.apps.iter().find(|a| a.name == name) else {
            return not_found();
        };
        match (method, rest) {
            ("GET", "_talk") => self.talk_of(request, app),
            ("POST", "new" | "ask") if app.talk.script.is_none() => not_found(),
            ("POST", "hear") if app.talk.hear.is_none() => not_found(),
            ("POST", "new" | "ask" | "hear") if !self.from_view(request, name) => Reply::text(403, NOT_FROM_THE_VIEW),
            ("POST", "new") => server::new_conversation(request, &app.talk, &self.door),
            ("POST", "ask") => server::say(request, &app.talk, &self.door),
            ("POST", "hear") => server::hear(request, &app.talk, &self.door),
            ("GET", rest) => match rest.strip_prefix("data/") {
                Some(inside) => file(&app.folder.join("data"), inside),
                None => file(&app.folder.join("view"), rest),
            },
            _ => not_found(),
        }
    }

    /// The home app is reached by a redirect, so its view's relative paths stay right.
    fn root(&self) -> Reply {
        match &self.root {
            Root::List(page) => shown("text/html; charset=utf-8", page.as_bytes().to_vec()),
            Root::App(name) => {
                let headers = vec![("Location", format!("/{name}/"))];
                Reply { status: 302, kind: "text/plain; charset=utf-8", headers, body: format!("/{name}/").into_bytes() }
            }
        }
    }

    /// What the included script needs: this view's token, whether there is a line, a button.
    fn talk_of(&self, request: &Request, app: &App) -> Reply {
        if !self.from_view(request, &app.name) {
            return Reply::text(403, NOT_FROM_THE_VIEW);
        }
        let line = app.talk.script.is_some();
        let token = if line { app.talk.token.as_str() } else { "" };
        let button = app.talk.hear.is_some();
        let body = format!("{{\"token\":\"{token}\",\"line\":{line},\"button\":{button}}}");
        Reply { status: 200, kind: "application/json", headers: Vec::new(), body: body.into_bytes() }
    }

    /// The page a request comes from, by its `Referer`: its origin allowed as an
    /// `Origin` is, and its path inside `/<app>/`, with no `.` nor `..` in it.
    fn from_view(&self, request: &Request, name: &str) -> bool {
        let Some(referer) = request.header("referer") else { return false };
        let Some((scheme, rest)) = referer.split_once("://") else { return false };
        let Some(slash) = rest.find('/') else { return false };
        let (authority, path) = rest.split_at(slash);
        if !self.door.allows(Some(&format!("{scheme}://{authority}")), request) {
            return false;
        }
        let path = path.split(['?', '#']).next().unwrap_or("");
        let Some(inside) = path.strip_prefix(&format!("/{name}/")) else { return false };
        inside.split('/').all(|s| files::decoded(s).is_some_and(|s| s != "." && s != ".."))
    }
}

/// An answer the browser shows, under the policy.
fn shown(kind: &'static str, body: Vec<u8>) -> Reply {
    let headers = vec![
        ("Content-Security-Policy", VIEW_POLICY.to_string()),
        ("Referrer-Policy", "same-origin".to_string()),
    ];
    Reply { status: 200, kind, headers, body }
}

fn file(root: &Path, rest: &str) -> Reply {
    let Some(path) = files::resolve(root, rest) else { return not_found() };
    match std::fs::read(&path) {
        Ok(body) => shown(files::kind(&path), body),
        Err(_) => not_found(),
    }
}

/// `[{"name":"…","title":"…"}, …]`, in the order of the names, nothing else.
fn apps_json(apps: &[(String, String)]) -> String {
    let one: Vec<String> = apps
        .iter()
        .map(|(name, title)| format!("{{\"name\":{},\"title\":{}}}", json_string(name), json_string(title)))
        .collect();
    format!("[{}]", one.join(","))
}

/// A JSON string; `<`, `>` and `&` written as escapes too, so it is never read as HTML.
fn json_string(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 || matches!(c, '<' | '>' | '&' | '\u{2028}' | '\u{2029}') => {
                out.push_str(&format!("\\u{:04x}", c as u32))
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The plain home: a list of links, one an app, its title as the text.
fn list_page(title: &str, apps: &[(String, String)]) -> String {
    let title = escape(title);
    let mut list = String::new();
    for (name, app_title) in apps {
        list.push_str(&format!("<li><a href=\"/{name}/\">{}</a></li>\n", escape(app_title)));
    }
    let list = if list.is_empty() { "<p>No app yet.</p>\n".to_string() } else { format!("<ul>\n{list}</ul>\n") };
    format!(
        "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <meta name=\"color-scheme\" content=\"light dark\">\n<title>{title}</title>\n\
         <style>{HOME_STYLE}</style>\n</head>\n<body>\n<h1>{title}</h1>\n{list}</body>\n</html>\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_home_lists_titles_as_text_or_says_there_is_none() {
        let page = list_page("Mes <apps>", &[("cave".into(), "La <b>cave</b>".into())]);
        assert!(page.contains("<a href=\"/cave/\">La &lt;b&gt;cave&lt;/b&gt;</a>"));
        assert!(page.contains("<h1>Mes &lt;apps&gt;</h1>"));
        assert!(list_page("t", &[]).contains("No app yet."));
    }

    #[test]
    fn the_list_of_apps_is_json_with_its_strings_escaped() {
        let apps = [("cave".into(), "La \"cave\" <b>\\\n".into()), ("notes".into(), "Notes".into())];
        assert_eq!(
            apps_json(&apps),
            "[{\"name\":\"cave\",\"title\":\"La \\\"cave\\\" \\u003cb\\u003e\\\\\\u000a\"},{\"name\":\"notes\",\"title\":\"Notes\"}]"
        );
        assert_eq!(apps_json(&[]), "[]");
    }

    #[test]
    fn the_policy_names_no_other_address() {
        for word in ["http", "*", "'unsafe-eval'"] {
            assert!(!VIEW_POLICY.contains(word), "{word}");
        }
        assert!(VIEW_POLICY.contains("connect-src 'self'"));
    }
}
