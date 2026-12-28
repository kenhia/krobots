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
//! frozen. [`admit`] refuses to run one, or any part of one, unless the
//! build playing it is the clean commit the programs were frozen at. The
//! committed held-out list, [`RESERVED`], is compiled in, so its seeds are
//! refused under any other name too.
//!
//! Running part of a held-out list is seeing that part. Do not tune on what
//! it showed and then report the same seeds as fresh evidence; and a repeat
//! of the same frozen experiment confirms it, but adds no evidence.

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
}

/// The committed held-out list's text.
const RESERVED: &str = include_str!("../../../eval/seeds/heldout-100.txt");

/// Whether `seed` is on the committed held-out list.
pub fn is_reserved(seed: u64) -> bool {
    SeedList::parse("heldout-100", RESERVED)
        .expect("the committed list is well formed")
        .seeds
        .contains(&seed)
}

/// Whether seeds of this kind may be run now, by the build with commit
/// `build` (`krobots_run::BUILD`). `frozen` is what `--frozen` gave.
///
/// - A development list may not hold a reserved seed.
/// - Held-out seeds need `frozen` to name this very build: the 12 characters
///   it records, or a full 40-character hash that starts with them. A
///   shorter name, another commit, and a build that is dirty or cannot tell
///   are refused.
pub fn admit(kind: Kind, seeds: &[u64], frozen: Option<&str>, build: &str) -> Result<(), String> {
    if kind == Kind::Development {
        return match seeds.iter().find(|s| is_reserved(**s)) {
            Some(s) => Err(format!(
                "seed {s} is reserved: it is on the committed held-out list"
            )),
            None => Ok(()),
        };
    }
    let frozen = frozen.ok_or(
        "these seeds are held out: they are not to be run until the programs are frozen. \
         Name the commit they were frozen at with --frozen COMMIT",
    )?;
    let hex = |s: &str| s.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f'));
    if build.len() != 12 || !hex(build) {
        return Err(format!(
            "held-out seeds need a build of a clean commit; this one is {build}"
        ));
    }
    if !hex(frozen) || !matches!(frozen.len(), 12 | 40) {
        return Err(format!(
            "--frozen {frozen:?}: give the 12 characters a build records, or the full commit"
        ));
    }
    if !frozen.starts_with(build) {
        return Err(format!(
            "--frozen {frozen}: this build is {build}. Check that commit out and build it"
        ));
    }
    Ok(())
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
    fn held_out_seeds_need_the_very_build_they_were_frozen_at() {
        let held = committed("heldout-100").seeds;
        let build = "0123456789ab";
        let full = "0123456789abcdef0123456789abcdef01234567";
        let admit = |frozen, build| admit(Kind::HeldOut, &held[..1], frozen, build);
        assert_eq!(admit(Some(build), build), Ok(()));
        assert_eq!(admit(Some(full), build), Ok(()));
        assert!(admit(None, build).unwrap_err().contains("--frozen"));
        for frozen in [
            "0123456",       // the start of it, but short
            "0123456789abc", // neither length
            "86736ca99999",  // another commit
            "0123456789AB",
            "soon",
            "",
        ] {
            assert!(admit(Some(frozen), build).is_err(), "{frozen}");
        }
        for build in ["0123456789ab-dirty", "unknown", "0123456"] {
            for frozen in ["0123456789ab", build] {
                let e = admit(Some(frozen), build).unwrap_err();
                assert!(e.contains("clean commit"), "{build}: {e}");
            }
        }
    }

    #[test]
    fn a_reserved_seed_is_refused_in_a_development_list() {
        let (dev, held) = (committed("dev-32"), committed("heldout-100"));
        let build = "0123456789ab-dirty";
        assert_eq!(admit(Kind::Development, &dev.seeds, None, build), Ok(()));
        let mixed = [1101, held.seeds[99]];
        let e = admit(Kind::Development, &mixed, Some("0123456789ab"), build).unwrap_err();
        assert!(e.contains("reserved"), "{e}");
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
