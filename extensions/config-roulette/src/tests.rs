use super::*;

fn route(name: &str, path: &str) -> Route {
    Route {
        _name: name.to_string(),
        path: path.to_string(),
    }
}

// Named routes can be found by id, name or path.
#[test]
fn finds_routes_by_resource_id() {
    let routes = vec![route("alpha", "/a"), route("beta", "/b")];
    assert_eq!(
        find_resource(&routes, "beta").map(|r| r.path.as_str()),
        Some("/b")
    );
    assert_eq!(
        find_resource(&routes, "1").map(|r| r.path.as_str()),
        Some("/b")
    );
    assert_eq!(
        find_resource(&routes, "/a").map(|r| r.path.as_str()),
        Some("/a")
    );
    assert!(find_resource(&routes, "missing").is_none());
}

// Duplicate names get stable index suffixes.
#[test]
fn resource_ids_are_unique() {
    let mut used = std::collections::HashSet::new();
    let a = resource_id(&route("same", "/a"), 0, &mut used);
    let b = resource_id(&route("same", "/b"), 1, &mut used);
    assert_eq!(a, "same");
    assert_eq!(b, "same-1");
}
