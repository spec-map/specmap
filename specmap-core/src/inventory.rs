use crate::types::Inventory;

pub fn diff_inventories(before: &Inventory, after: &Inventory) -> Vec<String> {
    let modified_or_added = after
        .iter()
        .filter(|(file, hash)| before.get(*file) != Some(*hash))
        .map(|(file, _)| file.clone());
    let removed = before
        .keys()
        .filter(|file| !after.contains_key(*file))
        .cloned();
    let mut changed: Vec<String> = modified_or_added.chain(removed).collect();
    changed.sort();
    changed.dedup();
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inventory(entries: &[(&str, &str)]) -> Inventory {
        entries
            .iter()
            .map(|(file, hash)| (file.to_string(), hash.to_string()))
            .collect()
    }

    #[test]
    fn lists_a_modified_file() {
        let before = inventory(&[("a.rb", "1"), ("b.rb", "1")]);
        let after = inventory(&[("a.rb", "1"), ("b.rb", "2")]);

        assert_eq!(diff_inventories(&before, &after), vec!["b.rb"]);
    }

    #[test]
    fn lists_a_removed_file() {
        let before = inventory(&[("a.rb", "1"), ("b.rb", "1")]);
        let after = inventory(&[("a.rb", "1")]);

        assert_eq!(diff_inventories(&before, &after), vec!["b.rb"]);
    }

    #[test]
    fn lists_an_added_file() {
        let before = inventory(&[("a.rb", "1")]);
        let after = inventory(&[("a.rb", "1"), ("c.rb", "1")]);

        assert_eq!(diff_inventories(&before, &after), vec!["c.rb"]);
    }

    #[test]
    fn sorts_the_changes() {
        let before = inventory(&[("z.rb", "1"), ("a.rb", "1")]);
        let after = inventory(&[("m.rb", "1"), ("a.rb", "2")]);

        assert_eq!(
            diff_inventories(&before, &after),
            vec!["a.rb", "m.rb", "z.rb"]
        );
    }

    #[test]
    fn lists_nothing_for_equal_inventories() {
        let before = inventory(&[("a.rb", "1")]);

        assert_eq!(
            diff_inventories(&before, &before.clone()),
            Vec::<String>::new()
        );
    }
}
