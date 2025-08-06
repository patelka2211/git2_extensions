use std::{
    fmt::{self, Display},
    vec,
};

use anyhow::Result;
use git2::{Oid, Repository, Signature};
use serde::{Deserialize, Serialize};
use serde_json::{from_str, to_string};

#[derive(Serialize, Deserialize, Debug)]
pub struct Author {
    pub name: Option<String>,
    pub email: Option<String>,
}

impl Author {
    pub fn from_signature(sig: &Signature) -> Self {
        Author {
            name: sig.name().map(|s| s.to_string()),
            email: sig.email().map(|s| s.to_string()),
        }
    }
}

#[derive(Serialize, Deserialize, Debug)]
pub struct CommitData {
    pub id: String,
    pub msg: Option<String>,
    pub timestamp: i64,
    pub author: Author,
    pub committer: Author,
    pub parents: Vec<String>,
}

impl CommitData {
    pub fn to_json(&self) -> Result<String> {
        Ok(to_string(self)?)
    }

    pub fn from_json(json: &str) -> Result<CommitData> {
        Ok(from_str::<CommitData>(json)?)
    }
}

impl Display for CommitData {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", to_string(self).map_err(|_| fmt::Error)?)
    }
}

pub trait CommitExtensions {
    fn get_commit_info(&self, commit_id: &Oid) -> Result<CommitData>;
    fn get_commit_log(
        &self,
        starting_id: &Option<Oid>,
        count: &Option<u8>,
    ) -> Result<Vec<CommitData>>;
}

impl CommitExtensions for Repository {
    fn get_commit_info(&self, commit_id: &Oid) -> Result<CommitData> {
        let commit = self.find_commit(*commit_id)?;

        let msg = commit.message().map(|s| s.to_string());
        let timestamp = commit.time().seconds();
        let author = Author::from_signature(&commit.author());
        let committer = Author::from_signature(&commit.committer());

        let parents = commit
            .parent_ids()
            .map(|id| id.to_string())
            .collect::<Vec<_>>();

        Ok(CommitData {
            id: commit_id.to_string(),
            msg,
            timestamp,
            author,
            committer,
            parents,
        })
    }

    fn get_commit_log(
        &self,
        start_from: &Option<Oid>,
        count: &Option<u8>,
    ) -> Result<Vec<CommitData>> {
        let mut revwalk = self.revwalk()?;

        match start_from {
            Some(id) => {
                revwalk.push(*id)?;
            }
            None => {
                revwalk.push_head()?;
            }
        };

        let mut counter = count.unwrap_or(100);

        let mut vector = vec![];

        for item in revwalk {
            if counter <= 0 {
                break;
            }

            let item = item?;

            let commit_data = self.get_commit_info(&item)?;

            vector.push(commit_data);

            counter -= 1;
        }

        Ok(vector)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::to_string;

    use super::*;

    #[test]
    fn test_get_commit_info() -> Result<()> {
        let repo = Repository::open("./")?;

        let head_id = repo.head()?.peel_to_commit()?.id();

        let commit_data = repo.get_commit_info(&head_id)?;

        println!("{}", to_string(&commit_data)?);

        Ok(())
    }

    #[test]
    fn test_get_commit_graph() -> Result<()> {
        let repo = Repository::open("./")?;

        let vector = repo.get_commit_log(&None, &Some(2))?;

        println!("{:?}", vector);

        Ok(())
    }
}
