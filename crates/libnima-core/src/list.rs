//! A list of libraries: the libnima.yml at the top of a repository of several, which names them rather than being one.
//!
//! ```text
//! description: The libraries of the BLE products
//! requires:
//!   libnima: 1.6.0
//! libraries:
//!   - ./core              a folder beside this file
//!   - ./addon-*           every folder these match that holds a libnima.yml
//!   - someone/other       another repository on GitHub, or a folder of one
//! ```
//!
//! Given to a run, by its folder on disk or its repository on GitHub, it asks which of them to install, and those picked go
//! on as if each had been named: a folder by its path, and a folder of the list's repository as owner/name/folder at the
//! list's ref, so that all of them come from the same commit. The window offers them to tick, see look.rs.

use std::path::PathBuf;

use serde::Serialize;

use crate::choose;
use crate::download::{self, Client};
use crate::flow::{self, Kind, PlanError};
use crate::manifest::{self, MANIFEST_NAME, ManifestError};
use crate::paths;
use crate::report::{self, Ui};
use crate::yaml::Mapping;

/// One library a list names: how a run is given it, and what its own libnima.yml says it is.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Listed {
    /// As the list writes it, such as ./core, a folder a wildcard matched in place of the wildcard.
    pub entry: String,
    /// As a run is given it: the folder's path on disk, owner/name/folder@ref on GitHub, or another repository as the list
    /// writes it.
    pub given: String,
    pub name: String,
    pub version: String,
    pub description: String,
    /// Why it cannot be offered, empty when it can.
    pub why: String,
}

impl Listed {
    fn new(entry: &str, given: &str) -> Listed {
        Listed {
            entry: entry.to_string(),
            given: given.to_string(),
            name: String::new(),
            version: String::new(),
            description: String::new(),
            why: String::new(),
        }
    }

    fn left_out(entry: &str, why: String) -> Listed {
        Listed {
            why,
            ..Listed::new(entry, "")
        }
    }
}

/// A list, and each library in it read for what it is.
#[derive(Debug, Clone)]
pub struct List {
    /// The list as the run was given it.
    pub given: String,
    /// What it is called: the name of its folder, or of its repository.
    pub name: String,
    pub description: String,
    pub listed: Vec<Listed>,
}

/// Where a list's own folders are.
enum Home {
    Disk(PathBuf),
    /// owner/name, with the list's folder after it, and the ref the list was asked at, None for the default branch.
    Github {
        place: String,
        asked: Option<String>,
    },
}

impl Home {
    /// A folder of the list's own, as a run is given it.
    fn given(&self, folder: &str) -> String {
        match self {
            Home::Disk(root) => paths::posix(&root.join(folder)),
            Home::Github {
                place,
                asked: Some(asked),
            } => format!("{place}/{folder}@{asked}"),
            Home::Github { place, asked: None } => format!("{place}/{folder}"),
        }
    }

    /// The folders of the list's own that a pattern matches and that hold a libnima.yml, in order: each as a run is given it,
    /// and as ./ and its folder.
    fn matching(
        &self,
        pattern: &str,
        client: &mut Client,
    ) -> Result<Vec<(String, String)>, String> {
        match self {
            Home::Disk(root) => Ok(flow::folders_on_disk(&self.given(pattern))
                .into_iter()
                .map(|folder| {
                    (
                        paths::posix(&folder),
                        format!("./{}", paths::shown(&folder, root)),
                    )
                })
                .collect()),
            Home::Github { place, .. } => {
                let found = client
                    .candidates(&self.given(pattern))
                    .map_err(|error| error.message)?;
                let top = format!("{place}/");

                Ok(found
                    .into_iter()
                    .map(|given| {
                        let folder = given
                            .split('@')
                            .next()
                            .and_then(|named| named.strip_prefix(&top))
                            .unwrap_or_default()
                            .to_string();

                        (given, format!("./{folder}"))
                    })
                    .collect())
            }
        }
    }
}

/// The list `given` is, each library it names read for what it is, when the libnima.yml there is a list: None for a
/// library's. The reason, when it cannot be read, or is a list in a zip.
pub(crate) fn read(
    given: &str,
    reference: Option<&str>,
    client: &mut Client,
) -> Result<Option<List>, String> {
    let node = flow::peek(given, reference, client).map_err(|PlanError(message)| message)?;
    let data = node.as_map().expect("parse() gives a mapping");

    if !manifest::is_list(data) {
        return Ok(None);
    }

    read_list(given, reference, data, client).map(Some)
}

/// The list `given` is, from its parsed libnima.yml, each library it names read for what it is.
fn read_list(
    given: &str,
    reference: Option<&str>,
    data: &Mapping,
    client: &mut Client,
) -> Result<List, String> {
    let in_it = |error: ManifestError| match error.line {
        Some(line) => format!(
            "{given}, line {line} of its {MANIFEST_NAME}: {}",
            error.message
        ),
        None => format!("{given}: {}", error.message),
    };

    // Before anything else of it, as for a library: a list for a newer libNIMA may be written another way.
    manifest::check_version(data).map_err(in_it)?;

    let list = manifest::library_list(data)
        .map_err(in_it)?
        .expect("a list, as is_list() says");
    let home = home_of(given, reference, client)?;
    let name = match &home {
        Home::Disk(root) => root
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default(),
        Home::Github { place, .. } => place.rsplit('/').next().unwrap_or(place).to_string(),
    };
    let mut listed: Vec<Listed> = Vec::new();

    for entry in &list.entries {
        let found: Vec<(String, String)> = match entry.folder() {
            Some(folder) if manifest::is_pattern(folder) => match home.matching(folder, client) {
                Ok(found) if !found.is_empty() => found,
                Ok(_) => {
                    listed.push(Listed::left_out(
                        &entry.entry,
                        format!("no folder it matches holds a {MANIFEST_NAME}"),
                    ));
                    continue;
                }
                Err(why) => {
                    listed.push(Listed::left_out(&entry.entry, why));
                    continue;
                }
            },
            Some(folder) => vec![(home.given(folder), entry.entry.clone())],
            None => vec![(entry.entry.clone(), entry.entry.clone())],
        };

        for (each, written) in found {
            // A folder two lines take, such as ./core and ./*, is offered once.
            if listed.iter().any(|have| have.given == each) {
                continue;
            }

            listed.push(summary(&each, &written, reference, client));
        }
    }

    Ok(List {
        given: given.to_string(),
        name,
        description: list.description,
        listed,
    })
}

/// Where the folders a list names are: beside it on disk, or in its repository on GitHub at the ref it was asked at.
fn home_of(given: &str, reference: Option<&str>, client: &mut Client) -> Result<Home, String> {
    if !download::is_address(given) {
        let path = flow::expand_user(given);

        match flow::kind_of(&path) {
            Kind::Folder => {
                let root = paths::resolve(&path);

                return Ok(Home::Disk(download::find_root(&root).unwrap_or(root)));
            }
            Kind::Zip => {
                return Err(format!(
                    "{given} is a list of libraries, in a zip, which libNIMA does not take apart for the libraries it \
                     names: unpack it and give its folder, or give its repository on GitHub."
                ));
            }
            Kind::File | Kind::Nothing => {}
        }
    }

    let (place, asked) = client
        .place(given, reference)
        .map_err(|error| error.message)?;

    Ok(Home::Github { place, asked })
}

/// A library a list names, read for its name, version and description, or why it cannot be offered.
fn summary(given: &str, entry: &str, reference: Option<&str>, client: &mut Client) -> Listed {
    let mut listed = Listed::new(entry, given);

    let node = match flow::peek(given, reference, client) {
        Ok(node) => node,
        Err(PlanError(why)) => {
            listed.why = why;
            return listed;
        }
    };
    let data = node.as_map().expect("parse() gives a mapping");

    if manifest::is_list(data) {
        listed.why = "it is a list itself: give it to libnima on its own".to_string();
        return listed;
    }

    // One line each, as a description can come as a block of text.
    let text = |key: &str| {
        data.given(key)
            .map(|node| node.text().split_whitespace().collect::<Vec<_>>().join(" "))
            .unwrap_or_default()
    };

    listed.name = text("name");
    listed.version = text("version");
    listed.description = text("description");

    // A file with no name is the install's to refuse, with the reason: here it goes by its folder.
    if listed.name.is_empty() {
        listed.name = entry
            .trim_end_matches('/')
            .rsplit('/')
            .next()
            .unwrap_or(entry)
            .to_string();
    }

    listed
}

/// "1 library", "3 libraries".
fn libraries(count: usize) -> String {
    if count == 1 {
        "1 library".to_string()
    } else {
        format!("{count} libraries")
    }
}

/// What each library offered is picked by: its name, and where two have one, the name with where it is.
fn options_of(offered: &[&Listed]) -> Vec<String> {
    offered
        .iter()
        .map(|listed| {
            if offered
                .iter()
                .filter(|other| other.name == listed.name)
                .count()
                > 1
            {
                format!("{} ({})", listed.name, listed.entry)
            } else {
                listed.name.clone()
            }
        })
        .collect()
}

/// Which of a list's libraries to install, asked: each one picked as a run is given it, in the list's order. None once the
/// reason is shown, as when nobody is there to pick, since a list is no library to take whole.
pub(crate) fn pick(list: &List, ui: &mut dyn Ui) -> Option<Vec<String>> {
    for left in list.listed.iter().filter(|listed| !listed.why.is_empty()) {
        ui.say(report::warn(format!(
            "{} is left out: {}",
            left.entry, left.why
        )));
    }

    let offered: Vec<&Listed> = list
        .listed
        .iter()
        .filter(|listed| listed.why.is_empty())
        .collect();

    if offered.is_empty() {
        ui.error(&format!(
            "{} lists no library that can be read.",
            list.given
        ));
        return None;
    }

    let options = options_of(&offered);
    let shown: Vec<String> = offered
        .iter()
        .zip(&options)
        .map(|(listed, option)| {
            let mut line = option.clone();

            if !listed.version.is_empty() {
                line.push(' ');
                line.push_str(&listed.version);
            }

            if !listed.description.is_empty() {
                line.push_str(": ");
                line.push_str(&listed.description);
            }

            line
        })
        .collect();
    let count = libraries(offered.len());
    let heading = format!("{} lists {count}:", list.given);

    match choose::ask_shown(&heading, "Which to install: ", &options, &shown, true, ui) {
        Some(picked) => Some(
            offered
                .iter()
                .zip(&options)
                .filter(|(_, option)| picked.contains(option))
                .map(|(listed, _)| listed.given.clone())
                .collect(),
        ),
        None => {
            ui.error(&format!(
                "{} lists {count}: {}. Pick the ones to install when asked, or name each instead, as in: libnima {}",
                list.given,
                options.join(", "),
                offered[0].given
            ));
            None
        }
    }
}

/// The list `given` is, read for the picking, and the libraries picked of it, each as a run is given it. None once the
/// reason is shown.
pub(crate) fn picked_from(
    given: &str,
    reference: Option<&str>,
    data: &Mapping,
    client: &mut Client,
    ui: &mut dyn Ui,
) -> Option<Vec<String>> {
    match read_list(given, reference, data, client) {
        Ok(list) => pick(&list, ui),
        Err(why) => {
            ui.error(&why);
            None
        }
    }
}
