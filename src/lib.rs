mod branch;
mod commit;

use git2::Repository;

pub use crate::{
    branch::BranchData,
    commit::{Author, CommitData},
};

pub struct ExtendedRepository<'a> {
    original_repository: &'a Repository,
}

pub trait Extensions {
    fn from_extensions(&self) -> ExtendedRepository;
}

impl Extensions for Repository {
    fn from_extensions(&self) -> ExtendedRepository {
        ExtendedRepository {
            original_repository: self,
        }
    }
}
