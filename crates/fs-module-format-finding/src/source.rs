//! One declaration the finder may use, with what the host knows about it.
//!
//! Pattern: Value Object - a borrowed declaration plus plain words (the package it comes from, trust, presence); the crate
//! holds no list of its own.

use fs_core_format::FormatSpec;

use crate::{PackageId, Presence, Trust};

/// A declared format and the facts only the host knows: which package it comes from, is that package verified, is it
/// installed.
#[derive(Debug, Clone)]
pub struct Source<'a> {
    /// The package that declares the format. Two sources of the SAME package for one type are not a conflict.
    pub package: PackageId,
    /// The declaration of the format.
    pub spec: &'a FormatSpec,
    /// Whether its package is verified; only then can its magic give `Content`.
    pub trust: Trust,
    /// Whether its package is installed or a catalog copy.
    pub presence: Presence,
}

impl<'a> Source<'a> {
    /// A declaration of an installed, verified package: the one kind that counts for opening now.
    #[must_use]
    pub const fn installed(package: PackageId, spec: &'a FormatSpec) -> Self {
        Self {
            package,
            spec,
            trust: Trust::Verified,
            presence: Presence::Installed,
        }
    }

    /// A declaration known from a catalog copy (not installed), with the given trust.
    #[must_use]
    pub const fn catalog_copy(package: PackageId, spec: &'a FormatSpec, trust: Trust) -> Self {
        Self {
            package,
            spec,
            trust,
            presence: Presence::CatalogCopy,
        }
    }
}
