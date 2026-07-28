use std::collections::HashMap;

use uuid::Uuid;

/// W3C web element identifier — the JSON key of a web element reference.
pub const ELEMENT_KEY: &str = "element-6066-11e4-a52e-4f735466cecf";

/// Represents a `WebDriver` element reference
#[derive(Debug, Clone)]
pub struct ElementRef {
    /// `WebDriver` element ID (returned to client)
    pub id: String,
    /// JavaScript variable name holding the element reference
    pub js_ref: String,
}

/// Storage for element references within a session
#[derive(Debug, Default)]
pub struct ElementStore {
    elements: HashMap<String, ElementRef>,
}

impl ElementStore {
    pub fn new() -> Self {
        Self {
            elements: HashMap::new(),
        }
    }

    /// Store a new element and return its reference
    pub fn store(&mut self) -> ElementRef {
        let id = Uuid::new_v4().to_string();
        // Remove hyphens from UUID for valid JS variable name
        let id_no_hyphens = id.replace('-', "");
        let js_ref = format!("__wd_el_{id_no_hyphens}");

        let elem_ref = ElementRef {
            id: id.clone(),
            js_ref,
        };

        self.elements.insert(id, elem_ref.clone());
        elem_ref
    }

    /// Register an element id minted in the page — an execute-script result
    /// serialised a DOM node into a web element reference (W3C §13.2.1 JSON
    /// clone). `js_ref` derives from the id by the same rule `store()` uses,
    /// which is what lets the page-side wrapper stash the node at a location
    /// the store can predict. Get-or-insert: a script may echo an
    /// already-known reference back out in its result.
    pub fn register(&mut self, id: &str) -> ElementRef {
        if let Some(existing) = self.elements.get(id) {
            return existing.clone();
        }
        let js_ref = format!("__wd_el_{}", id.replace('-', ""));
        let elem_ref = ElementRef {
            id: id.to_string(),
            js_ref,
        };
        self.elements.insert(id.to_string(), elem_ref.clone());
        elem_ref
    }

    /// Get element by `WebDriver` ID
    pub fn get(&self, id: &str) -> Option<&ElementRef> {
        self.elements.get(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_store_element() {
        let mut store = ElementStore::new();
        let elem = store.store();

        assert!(!elem.id.is_empty());
        assert!(elem.js_ref.starts_with("__wd_el_"));
        // js_ref uses ID without hyphens
        assert!(elem.js_ref.contains(&elem.id.replace('-', "")));
    }

    #[test]
    fn test_get_element() {
        let mut store = ElementStore::new();
        let elem = store.store();
        let id = elem.id.clone();

        let retrieved = store.get(&id).expect("element should exist");
        assert_eq!(retrieved.id, id);
    }

    #[test]
    fn register_derives_js_ref_from_the_given_id() {
        let mut store = ElementStore::new();
        let elem = store.register("0f81e076-146a-4c5e-a3f6-c5c633408c47");

        assert_eq!(elem.id, "0f81e076-146a-4c5e-a3f6-c5c633408c47");
        assert_eq!(elem.js_ref, "__wd_el_0f81e076146a4c5ea3f6c5c633408c47");
        assert!(store.get(&elem.id).is_some());
    }

    #[test]
    fn register_is_get_or_insert_for_known_ids() {
        let mut store = ElementStore::new();
        let stored = store.store();
        let registered = store.register(&stored.id);

        assert_eq!(registered.id, stored.id);
        assert_eq!(registered.js_ref, stored.js_ref);
    }

    #[test]
    fn test_js_ref_uses_id_without_hyphens() {
        let mut store = ElementStore::new();
        let elem1 = store.store();
        let elem2 = store.store();

        // js_ref should use ID with hyphens removed for valid JS variable name
        assert_eq!(
            elem1.js_ref,
            format!("__wd_el_{}", elem1.id.replace('-', ""))
        );
        assert_eq!(
            elem2.js_ref,
            format!("__wd_el_{}", elem2.id.replace('-', ""))
        );
    }
}
