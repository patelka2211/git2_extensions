use anyhow::Result;
use git2::{BranchType, Repository};
use serde::{Deserialize, Serialize};
use serde_json::{from_str, to_string};

#[derive(Debug, Serialize, Deserialize)]
pub struct BranchData {
    pub name: String,
    pub is_head: bool,
    pub reference: String,
}

impl BranchData {
    pub fn to_json(&self) -> Result<String> {
        Ok(to_string(self)?)
    }

    pub fn from_json(json: &str) -> Result<Self> {
        Ok(from_str::<Self>(json)?)
    }
}

pub trait BranchExtensions {
    fn get_branch_list(&self, branch_type: &Option<BranchType>) -> Result<Vec<BranchData>>;
}

impl BranchExtensions for Repository {
    fn get_branch_list(&self, branch_type: &Option<BranchType>) -> Result<Vec<BranchData>> {
        let branches = self.branches(*branch_type)?;

        let mut vector = vec![];

        for branch in branches {
            let branch = branch?.0;

            let reference = branch.get().peel_to_commit()?.id().to_string();
            let is_head = branch.is_head();
            let name = branch.name()?.map(|str| str.to_string());

            match name {
                Some(name) => {
                    vector.push(BranchData {
                        reference,
                        is_head,
                        name,
                    });
                }
                None => {}
            }
        }

        Ok(vector)
    }
}

#[cfg(test)]
mod test {
    use anyhow::Result;
    use git2::{BranchType, Repository};

    use crate::BranchExtensions;

    #[test]
    fn test_get_branch_list() -> Result<()> {
        let repo = Repository::open("./")?;

        let data = repo.get_branch_list(&Some(BranchType::Remote))?;

        println!("{:?}", data);

        Ok(())
    }
}
