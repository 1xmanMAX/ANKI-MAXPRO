// Copyright: Anki Software, LLC and contributors
// License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

//! Anki MaxPro fork additions to the core library.
//!
//! Kept in this module (plus `proto/anki/maxpro.proto`) so that upstream
//! Anki changes merge with minimal conflicts. See docs/maxpro/README-MAXPRO.md.

pub mod bulk;
mod confidence;
mod exam;
mod explain;
mod goals;
pub(crate) mod package;
mod quality;
mod service;
mod session;
pub mod settings;
mod store;
mod sync;
