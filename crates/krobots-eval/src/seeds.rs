//! Seed lists: named files, each marked as development or held-out.
//!
//! ```text
//! # comment
//! kind: development
//! 1101
//! 1102
//! ```
//!
//! A held-out list is for the reported comparison, once the programs are
//! frozen. [`SeedList::admit`] refuses to run one, or any part of one,
//! without the commit the programs were frozen at.

/// What a seed list may be used for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Run as often as you like.
    Development,
    /// Not to be run until the programs are frozen.
    HeldOut,
}

impl Kind {
    /// Its name in the file and in every record.
    pub fn name(self) -> &'static str {
        match self {
            Kind::Development => "development",
            Kind::HeldOut => "held-out",
        }
    }
}

/// A seed list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeedList {
    /// The file's name, without its folder or extension.
    pub name: String,
    /// What it may be used for.
    pub kind: Kind,
    /// Its seeds, in the file's order.
    pub seeds: Vec<u64>,
}

impl SeedList {
    /// Reads a list's text. The kind is required: a list that forgot to say
    /// it is held out must not pass for a development list.
    pub fn parse(name: &str, text: &str) -> Result<Self, String> {
        let mut kind = None;
        let mut seeds = Vec::new();
        for (n, line) in (1..).zip(text.lines()) {
            let line = line.trim();
            let bad = |why: &str| format!("{name}, line {n}: {why}: {line:?}");
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some(k) = line.strip_prefix("kind:") {
                let k = [Kind::Development, Kind::HeldOut]
                    .into_iter()
                    .find(|x| x.name() == k.trim())
                    .ok_or(bad("not development or held-out"))?;
                if kind.replace(k).is_some() {
                    return Err(bad("a second kind"));
                }
                continue;
            }
            let seed: u64 = line.parse().map_err(|_| bad("not a seed"))?;
            if seeds.contains(&seed) {
                return Err(bad("a repeated seed"));
            }
            seeds.push(seed);
        }
        if seeds.is_empty() {
            return Err(format!("{name}: no seeds"));
        }
        Ok(Self {
            name: name.to_string(),
            kind: kind.ok_or(format!("{name}: no `kind:` line"))?,
            seeds,
        })
    }

    /// Reads a list from a file.
    pub fn read(path: &str) -> Result<Self, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
        let name = std::path::Path::new(path)
            .file_stem()
            .map_or(path.into(), |s| s.to_string_lossy());
        Self::parse(&name, &text)
    }

    /// Whether this list may be run now. `frozen` is the commit the
    /// programs were frozen at, as given on the command line; `build` is the
    /// build about to play. A held-out list needs both to be real commits:
    /// results from uncommitted code could not be reproduced, and the list
    /// is spent once it has been seen.
    pub fn admit(&self, frozen: Option<&str>, build: &str) -> Result<(), String> {
        if self.kind == Kind::Development {
            return Ok(());
        }
        let commit = frozen.ok_or(format!(
            "{} is a held-out list: it is not to be run until the programs are frozen. \
             Name the commit they were frozen at with --frozen COMMIT",
            self.name
        ))?;
        let is_commit = |s: &str| {
            (7..=40).contains(&s.len()) && s.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f'))
        };
        if !is_commit(commit) {
            return Err(format!(
                "--frozen {commit:?}: not a commit hash (7 to 40 hex digits)"
            ));
        }
        if !is_commit(build) {
            return Err(format!(
                "{} is a held-out list, and this build ({build}) is not a clean commit",
                self.name
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn committed(file: &str) -> SeedList {
        SeedList::read(&format!(
            "{}/../../eval/seeds/{file}.txt",
            env!("CARGO_MANIFEST_DIR")
        ))
        .unwrap()
    }

    #[test]
    fn the_committed_lists_are_what_they_say_and_share_no_seed() {
        let (dev, held) = (committed("dev-32"), committed("heldout-100"));
        assert_eq!((dev.kind, dev.seeds.len()), (Kind::Development, 32));
        assert_eq!((held.kind, held.seeds.len()), (Kind::HeldOut, 100));
        assert!(dev.seeds.iter().all(|s| !held.seeds.contains(s)));
    }

    #[test]
    fn a_held_out_list_needs_a_frozen_commit_and_a_clean_build() {
        let held = committed("heldout-100");
        let build = "0123456789ab";
        assert!(held.admit(None, build).unwrap_err().contains("--frozen"));
        assert!(held.admit(Some("soon"), build).is_err());
        assert!(held.admit(Some("86736ca"), "unknown").is_err());
        assert!(held
            .admit(Some("86736ca"), "0123456789ab-dirty")
            .unwrap_err()
            .contains("not a clean commit"));
        assert_eq!(held.admit(Some("86736ca"), build), Ok(()));
        let dev = committed("dev-32");
        assert_eq!(dev.admit(None, "0123456789ab-dirty"), Ok(()));
    }

    #[test]
    fn a_list_must_say_what_it_is_and_repeat_nothing() {
        let refused = |text: &str| SeedList::parse("x", text).unwrap_err();
        assert!(refused("1\n2\n").contains("no `kind:`"));
        assert!(refused("kind: development\n").contains("no seeds"));
        assert!(refused("kind: secret\n1\n").contains("not development"));
        assert!(refused("kind: held-out\nkind: development\n1\n").contains("second kind"));
        assert!(refused("kind: development\n1\n2\n1\n").contains("line 4: a repeated seed"));
        assert!(refused("kind: development\n-1\n").contains("not a seed"));
        let ok = SeedList::parse("x", "# note\r\nkind: held-out\r\n\r\n7\r\n3\r\n").unwrap();
        assert_eq!((ok.kind, ok.seeds), (Kind::HeldOut, vec![7, 3]));
    }
}
