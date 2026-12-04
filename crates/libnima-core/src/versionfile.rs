//! The version file: a header a library asks for with `version_header`, which libNIMA writes from `version:` in its
//! libnima.yml, so the code can say which version it is with the number written nowhere else by hand.
//!
//! The library's repository keeps a copy too, so it builds without libNIMA, and libNIMA's editor writes that copy again
//! whenever it saves libnima.yml.

use std::fs;
use std::path::{Path, PathBuf};

use regex::Regex;

use crate::manifest::{self, version_tuple};
use crate::paths;
use crate::yaml::Node;

/// The libNIMA that first reads `version_header`. An older one leaves the file out, unless headers lists it too.
pub const SINCE: &str = "1.5.0";

/// The front of every C name in the file: the library's name in capitals, with every other character as _. None when that
/// is no C name, as a name starting with a digit is not.
pub fn prefix(name: &str) -> Option<String> {
    let prefix: String = name
        .chars()
        .map(|one| {
            if one.is_ascii_alphanumeric() {
                one.to_ascii_uppercase()
            } else {
                '_'
            }
        })
        .collect();

    (!prefix.is_empty() && !prefix.starts_with(|one: char| one.is_ascii_digit())).then_some(prefix)
}

/// What stops a version from going into the file, or None. NAME_VERSION holds the minor and the patch in 8 bits each and
/// the major in 16, so it compares correctly in #if on every compiler, a 16 bit int's included.
pub fn version_problem(version: &str) -> Option<String> {
    let Some((major, minor, patch)) = version_tuple(version) else {
        return Some(format!(
            "version is {version}, and the version file needs three numbers, like 1.0.0"
        ));
    };

    if major > 65535 || minor > 255 || patch > 255 {
        return Some(format!(
            "version is {version}, and the version file holds a minor and a patch up to 255 and a major up to 65535"
        ));
    }

    None
}

/// The file, for a library of this name and version. `file` is the file's own name, for its @file line, and `license` the
/// licence's SPDX name, or empty.
pub fn text(name: &str, file: &str, version: (u64, u64, u64), license: &str) -> Option<String> {
    let p = prefix(name)?;
    let (major, minor, patch) = version;
    let licence = if license.trim().is_empty() {
        String::new()
    } else {
        format!(" *\n * SPDX-License-Identifier: {}\n", license.trim())
    };
    let pad = |macro_name: String, width: usize| format!("{macro_name:<width$}");
    // The values in one column, three spaces past the longest name.
    let width = format!("#define {p}_VERSION_TEXT_(x)").len() + 3;
    let define = |rest: &str| pad(format!("#define {p}_{rest}"), width);

    Some(format!(
        "/**\n\
         \x20* @file        {file}\n\
         \x20* @brief       The version of {name}, written by libNIMA from libnima.yml.\n\
         \x20*\n\
         \x20* Change version: in libnima.yml, not this file. libNIMA writes it again on every\n\
         \x20* install, and its editor whenever it saves libnima.yml.\n\
         {licence}\
         \x20*/\n\
         \n\
         #ifndef {p}_VERSION_H\n\
         #define {p}_VERSION_H\n\
         \n\
         {major_line}{major}\n\
         {minor_line}{minor}\n\
         {patch_line}{patch}\n\
         \n\
         /** The version as one number, for #if {p}_VERSION >= {p}_VERSION_OF(1, 2, 0). */\n\
         #define {p}_VERSION_OF(major, minor, patch)  ((major) * 65536UL + (minor) * 256UL + (patch))\n\
         {version_line}{p}_VERSION_OF({p}_VERSION_MAJOR, {p}_VERSION_MINOR, {p}_VERSION_PATCH)\n\
         \n\
         /** The version as text, such as \"1.2.0\", made from the three numbers. */\n\
         {string_line}{p}_VERSION_TEXT({p}_VERSION_MAJOR) \".\" \\\n\
         {indent}{p}_VERSION_TEXT({p}_VERSION_MINOR) \".\" \\\n\
         {indent}{p}_VERSION_TEXT({p}_VERSION_PATCH)\n\
         {text_line}{p}_VERSION_TEXT_(x)\n\
         {text_inner_line}#x\n\
         \n\
         #endif /* {p}_VERSION_H */\n",
        major_line = define("VERSION_MAJOR"),
        minor_line = define("VERSION_MINOR"),
        patch_line = define("VERSION_PATCH"),
        version_line = define("VERSION"),
        string_line = define("VERSION_STRING"),
        text_line = define("VERSION_TEXT(x)"),
        text_inner_line = define("VERSION_TEXT_(x)"),
        indent = " ".repeat(width),
    ))
}

/// The three numbers a version file says, read from its MAJOR, MINOR and PATCH lines, or None when one is missing.
pub fn numbers_in(text: &str, name: &str) -> Option<(u64, u64, u64)> {
    let p = regex::escape(&prefix(name)?);
    let number = |part: &str| -> Option<u64> {
        let pattern = Regex::new(&format!(
            r"(?m)^\s*#\s*define\s+{p}_VERSION_{part}\s+(\d+)\b"
        ))
        .ok()?;

        pattern.captures(text)?[1].parse().ok()
    };

    Some((number("MAJOR")?, number("MINOR")?, number("PATCH")?))
}

/// The same text, whichever line endings a checkout gave it.
pub fn same_text(one: &[u8], other: &[u8]) -> bool {
    let plain = |data: &[u8]| String::from_utf8_lossy(data).replace("\r\n", "\n");

    plain(one) == plain(other)
}

/// The version file a libnima.yml's text asks for, as libNIMA writes it, and where it goes in the library's folder. None
/// when the text asks for none, or cannot have one: what is wrong then is for the lint to say.
pub fn for_text(folder: &Path, text: &str) -> Option<(PathBuf, String)> {
    let node = manifest::parse(text).ok()?;
    let data = node.as_map()?;
    let place = data.given("version_header")?.text();
    let name = data.given("name")?.text();
    let version = data.given("version")?.text();
    let license = data.given("license").map(Node::text).unwrap_or_default();

    if manifest::version_header_problem(&place).is_some() || version_problem(&version).is_some() {
        return None;
    }

    let file = paths::leaf(&place).to_string();
    let made = self::text(&name, &file, version_tuple(&version)?, &license)?;

    Some((folder.join(paths::clean_posix(&place)), made))
}

/// Write the version file a libnima.yml's text asks for into the library's folder, when it is not there already as libNIMA
/// writes it. Some with where, when it was written.
pub fn write_for(folder: &Path, text: &str) -> Result<Option<PathBuf>, String> {
    let Some((path, made)) = for_text(folder, text) else {
        return Ok(None);
    };

    if fs::read(&path).is_ok_and(|have| same_text(&have, made.as_bytes())) {
        return Ok(None);
    }

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("Could not make {}: {error}", paths::posix(parent)))?;
    }

    fs::write(&path, made)
        .map_err(|error| format!("Could not write {}: {error}", paths::posix(&path)))?;

    Ok(Some(path))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_prefix_is_the_name_in_capitals_with_every_other_character_as_an_underscore() {
        assert_eq!(prefix("ee24").as_deref(), Some("EE24"));
        assert_eq!(prefix("my-lib.x").as_deref(), Some("MY_LIB_X"));
        assert_eq!(prefix("74hc595"), None, "no C name starts with a digit");
    }

    #[test]
    fn a_version_has_to_fit_the_one_number() {
        assert_eq!(version_problem("4.0.0"), None);
        assert_eq!(version_problem("65535.255.255"), None);
        assert!(version_problem("4.256.0").is_some());
        assert!(version_problem("65536.0.0").is_some());
        assert!(version_problem("4.0").is_some());
    }

    #[test]
    fn the_file_makes_the_string_and_the_number_from_the_three_numbers() {
        let made = text("ee24", "ee24_version.h", (4, 1, 2), "Apache-2.0").unwrap();

        assert_eq!(
            made,
            "/**\n\
             \x20* @file        ee24_version.h\n\
             \x20* @brief       The version of ee24, written by libNIMA from libnima.yml.\n\
             \x20*\n\
             \x20* Change version: in libnima.yml, not this file. libNIMA writes it again on every\n\
             \x20* install, and its editor whenever it saves libnima.yml.\n\
             \x20*\n\
             \x20* SPDX-License-Identifier: Apache-2.0\n\
             \x20*/\n\
             \n\
             #ifndef EE24_VERSION_H\n\
             #define EE24_VERSION_H\n\
             \n\
             #define EE24_VERSION_MAJOR      4\n\
             #define EE24_VERSION_MINOR      1\n\
             #define EE24_VERSION_PATCH      2\n\
             \n\
             /** The version as one number, for #if EE24_VERSION >= EE24_VERSION_OF(1, 2, 0). */\n\
             #define EE24_VERSION_OF(major, minor, patch)  ((major) * 65536UL + (minor) * 256UL + (patch))\n\
             #define EE24_VERSION            EE24_VERSION_OF(EE24_VERSION_MAJOR, EE24_VERSION_MINOR, EE24_VERSION_PATCH)\n\
             \n\
             /** The version as text, such as \"1.2.0\", made from the three numbers. */\n\
             #define EE24_VERSION_STRING     EE24_VERSION_TEXT(EE24_VERSION_MAJOR) \".\" \\\n\
             \x20                               EE24_VERSION_TEXT(EE24_VERSION_MINOR) \".\" \\\n\
             \x20                               EE24_VERSION_TEXT(EE24_VERSION_PATCH)\n\
             #define EE24_VERSION_TEXT(x)    EE24_VERSION_TEXT_(x)\n\
             #define EE24_VERSION_TEXT_(x)   #x\n\
             \n\
             #endif /* EE24_VERSION_H */\n"
        );
    }

    #[test]
    fn a_library_with_no_licence_has_no_spdx_line() {
        let made = text("ee24", "ee24_version.h", (1, 0, 0), "").unwrap();

        assert!(!made.contains("SPDX"), "{made}");
        assert!(
            made.contains(" * install, and its editor whenever it saves libnima.yml.\n */\n"),
            "{made}"
        );
    }

    #[test]
    fn the_numbers_are_read_back_from_the_file() {
        let made = text("my-lib", "my_lib_version.h", (3, 9, 1), "MIT").unwrap();

        assert_eq!(numbers_in(&made, "my-lib"), Some((3, 9, 1)));
        assert_eq!(
            numbers_in("#define OTHER_VERSION_MAJOR 1\n", "my-lib"),
            None
        );
    }

    #[test]
    fn saving_writes_the_file_once_and_only_for_a_file_that_asks_for_one() {
        let root = tempfile::tempdir().unwrap();
        let asking =
            "name: ee24\nversion: 4.0.0\nlicense: MIT\nversion_header: src/ee24_version.h\n";

        let written = write_for(root.path(), asking).unwrap();
        assert_eq!(written, Some(root.path().join("src/ee24_version.h")));
        assert_eq!(
            fs::read_to_string(root.path().join("src/ee24_version.h")).unwrap(),
            text("ee24", "ee24_version.h", (4, 0, 0), "MIT").unwrap()
        );
        assert_eq!(
            write_for(root.path(), asking).unwrap(),
            None,
            "already as it is written"
        );

        let newer = asking.replace("4.0.0", "4.1.0");
        assert!(write_for(root.path(), &newer).unwrap().is_some());
        assert_eq!(
            numbers_in(
                &fs::read_to_string(root.path().join("src/ee24_version.h")).unwrap(),
                "ee24"
            ),
            Some((4, 1, 0))
        );

        for text in [
            "name: ee24\nversion: 4.0.0\n",
            "name: ee24\nversion_header: src/ee24_version.h\n",
            "name: ee24\nversion: 4.0.0\nversion_header: ../ee24_version.h\n",
            "name: [\n",
        ] {
            assert_eq!(write_for(root.path(), text).unwrap(), None, "{text}");
        }
    }

    #[test]
    fn line_endings_do_not_make_a_file_another() {
        assert!(same_text(b"a\r\nb\r\n", b"a\nb\n"));
        assert!(!same_text(b"a\nb\n", b"a\nc\n"));
    }
}
