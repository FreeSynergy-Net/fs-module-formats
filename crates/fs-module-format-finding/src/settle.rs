//! Settles the declarations before matching: one source per package and type, and the conflicts between packages.
//!
//! Pattern: pure grouping step - the result does not depend on the order of the input.

use std::collections::BTreeMap;

use fs_core_value::MediaType;

use crate::{Conflict, PackageId, Party, Presence, Source, Trust};

/// The sources that may give candidates, and the conflicts found. Per type, each package is first reduced to ONE source,
/// the best of its copies by this fixed rule: installed over catalog copy, then verified over unverified, then the first
/// by the debug text of the declaration (a fixed order that does not depend on the input order). Equal copies are one.
/// If then only one package is left, there is no conflict and its source gives the candidate. If more than one package is
/// left, that is a conflict listing each package once (with the presence of its best source, so installed wins). A
/// single installed package keeps its candidate (catalog copies of OTHER packages are left out and listed); two or more
/// installed packages, or only catalog copies, are all left out.
pub fn settle<'s, 'a>(sources: &'s [Source<'a>]) -> (Vec<&'s Source<'a>>, Vec<Conflict>) {
    let mut by_type: BTreeMap<&MediaType, BTreeMap<&PackageId, &'s Source<'a>>> = BTreeMap::new();
    for source in sources {
        let best = by_type
            .entry(&source.spec.media_type)
            .or_default()
            .entry(&source.package)
            .or_insert(source);
        if rank(source) < rank(best) {
            *best = source;
        }
    }
    let mut kept = Vec::new();
    let mut conflicts = Vec::new();
    for (media_type, packages) in by_type {
        let entries: Vec<&'s Source<'a>> = packages.into_values().collect();
        if let [only] = entries.as_slice() {
            kept.push(*only);
            continue;
        }
        let installed: Vec<&'s Source<'a>> = entries
            .iter()
            .copied()
            .filter(|one| one.presence == Presence::Installed)
            .collect();
        let installed_kept = installed.len() == 1;
        kept.extend(installed.first().filter(|_| installed_kept));
        let mut parties: Vec<Party> = entries
            .iter()
            .map(|one| Party {
                package: one.package.clone(),
                presence: one.presence,
            })
            .collect();
        parties.sort();
        conflicts.push(Conflict {
            media_type: media_type.clone(),
            parties,
            installed_kept,
        });
    }
    (kept, conflicts)
}

/// The order of the copies of one package: smaller is better.
fn rank(source: &Source<'_>) -> (Presence, bool, String) {
    (
        source.presence,
        source.trust != Trust::Verified,
        format!("{:?}", source.spec),
    )
}
