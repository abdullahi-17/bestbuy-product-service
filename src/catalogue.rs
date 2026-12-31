use crate::model::Product;
use serde::{Deserialize, Serialize};
use std::{fs, io, path::Path};

#[derive(Clone, Serialize, Deserialize)]
pub struct Catalogue {
    pub products: Vec<Product>,
    pub next_id: i32,
}

impl Catalogue {
    pub fn load(path: &Path, seed: Vec<Product>) -> io::Result<Self> {
        match fs::read(path) {
            Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                let next_id = seed.iter().map(|p| p.id).max().unwrap_or(0) + 1;
                Ok(Self {
                    products: seed,
                    next_id,
                })
            }
            Err(e) => Err(e),
        }
    }

    // The caller holds the process mutex. Publish the new snapshot only after the rename.
    pub fn commit(&mut self, path: &Path, next: Self) -> io::Result<()> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let mut temp = path.as_os_str().to_owned();
        temp.push(".tmp");
        let file = fs::File::create(&temp)?;
        serde_json::to_writer(&file, &next)?;
        file.sync_all()?;
        fs::rename(&temp, path)?;
        *self = next;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reload_and_failed_write() {
        let dir = std::env::temp_dir().join(format!("retailops-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("catalogue.json");
        let mut store = Catalogue::load(&path, vec![]).unwrap();
        let mut next = store.clone();
        next.products.push(Product {
            id: 1,
            name: "Test".into(),
            price: 12.50,
            description: "Test item".into(),
            image: String::new(),
        });
        next.next_id = 2;
        store.commit(&path, next).unwrap();
        let mut reopened = Catalogue::load(&path, vec![]).unwrap();
        assert_eq!(reopened.products[0].price, 12.50);
        assert_eq!(reopened.next_id, 2);
        let mut change = reopened.clone();
        change.products.clear();
        assert!(reopened.commit(&path.join("blocked"), change).is_err());
        assert_eq!(reopened.products.len(), 1);
        fs::remove_file(path).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
