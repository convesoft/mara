//! The corpus generator (`support/corpus.rs`) and its checks.

#[path = "../support/corpus.rs"]
mod generator;

pub use generator::*;

mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use super::*;
    use crate::{PULL_REQUEST_SIZES, SEED};

    #[test]
    fn a_seed_gives_the_same_files() {
        let first = files(Corpus::generate(1, SEED).root());
        assert_eq!(first, files(Corpus::generate(1, SEED).root()));
        // Another seed gives other documents and other code, not only another README, which names
        // the seed.
        let other = files(Corpus::generate(1, SEED + 1).root());
        for suffix in [".mara.md", ".rs"] {
            let of = |files: &[(PathBuf, Vec<u8>)]| -> Vec<Vec<u8>> {
                (files.iter())
                    .filter(|(path, _)| path.to_string_lossy().ends_with(suffix))
                    .map(|(_, contents)| contents.clone())
                    .collect()
            };
            assert!(of(&first) != of(&other), "the same `{suffix}` files");
        }
    }

    #[test]
    fn larger_corpora_have_more_clusters_not_deeper_ones() {
        let shapes: Vec<[usize; 4]> = PULL_REQUEST_SIZES
            .iter()
            .map(|&size| {
                let corpus = Corpus::generate(size, SEED);
                let per_size = [corpus.items / size, corpus.documents / size];
                [
                    per_size[0],
                    per_size[1],
                    corpus.max_chain_depth,
                    corpus.max_fan_out,
                ]
            })
            .collect();
        assert_eq!(shapes[0][0], 200, "items at 1×: {shapes:?}");
        assert!(
            shapes[0][2] > 0 && shapes[0][3] > 1,
            "the 1× corpus has chains: {shapes:?}"
        );
        assert!(shapes.iter().all(|shape| *shape == shapes[0]), "{shapes:?}");
    }

    /// Every file below `root` with its contents, by relative path.
    fn files(root: &Path) -> Vec<(PathBuf, Vec<u8>)> {
        let mut files = Vec::new();
        let mut directories = vec![root.to_path_buf()];
        while let Some(directory) = directories.pop() {
            for entry in fs::read_dir(&directory).expect("read a corpus directory") {
                let path = entry.expect("read a corpus directory entry").path();
                if path.is_dir() {
                    directories.push(path);
                } else {
                    let contents = fs::read(&path).expect("read a corpus file");
                    let relative = path
                        .strip_prefix(root)
                        .expect("below the root")
                        .to_path_buf();
                    files.push((relative, contents));
                }
            }
        }
        files.sort();
        files
    }
}
