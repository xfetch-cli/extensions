use serde::Deserialize;
use std::io::{Read, Write};
use std::time::Duration;
use xfetch_extension_api::{
    ConfigProviderRequest, ConfigProviderResponse, KIND_CONFIG_PROVIDER, ProviderOperation,
    ProviderResource, with_timeout,
};

#[derive(Debug, Deserialize)]
struct Route {
    #[serde(default)]
    _name: String,
    path: String,
}

#[derive(Debug, Deserialize)]
struct RouletteArgs {
    routes: String,
    #[serde(default = "default_strategy")]
    strategy: Strategy,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Strategy {
    Random,
    Daily,
}

fn default_strategy() -> Strategy {
    Strategy::Daily
}

/// Local file reads only; 2 s is plenty.
const BUDGET: Duration = Duration::from_secs(2);

fn main() {
    let result = with_timeout(BUDGET, || {
        let request: ConfigProviderRequest = match read_stdin() {
            Ok(v) => v,
            Err(err) => {
                eprintln!("{}", err);
                std::process::exit(1);
            }
        };

        if request.kind != KIND_CONFIG_PROVIDER {
            eprintln!("Unsupported kind: {}", request.kind);
            std::process::exit(1);
        }

        if request.operation == ProviderOperation::Describe {
            return describe(&request);
        }

        let args: RouletteArgs = request
            .args
            .as_ref()
            .and_then(|v| serde_json::from_value(v.clone()).ok())
            .unwrap_or_else(|| RouletteArgs {
                routes: "~/.config/xfetch/routes.json".to_string(),
                strategy: default_strategy(),
            });

        let routes_path = expand_path(&args.routes);
        let content = match std::fs::read_to_string(&routes_path) {
            Ok(c) => c,
            Err(err) => {
                eprintln!(
                    "Failed to read routes file '{}': {}",
                    routes_path.display(),
                    err
                );
                std::process::exit(1);
            }
        };

        let all_routes: Vec<Route> = match serde_json::from_str(&content) {
            Ok(r) => r,
            Err(err) => {
                eprintln!("Failed to parse routes file: {}", err);
                std::process::exit(1);
            }
        };

        if all_routes.is_empty() {
            eprintln!("Routes file is empty");
            std::process::exit(1);
        }

        let index = match args.strategy {
            Strategy::Random => {
                let nanos = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .subsec_nanos();
                (nanos as usize) % all_routes.len()
            }
            Strategy::Daily => {
                let now = chrono_day();
                (now as usize) % all_routes.len()
            }
        };

        let chosen = match request.resource.as_deref() {
            Some(resource) => find_resource(&all_routes, resource),
            None => all_routes.get(index),
        }
        .unwrap_or_else(|| {
            eprintln!("Route resource not found");
            std::process::exit(1);
        });
        let config_path = expand_path(&chosen.path);

        let config_content = match std::fs::read_to_string(&config_path) {
            Ok(c) => c,
            Err(err) => {
                eprintln!("Failed to read config '{}': {}", config_path.display(), err);
                std::process::exit(1);
            }
        };

        let config: serde_json::Value = match serde_json::from_str(&config_content) {
            Ok(v) => v,
            Err(err) => {
                eprintln!(
                    "Failed to parse config '{}': {}",
                    config_path.display(),
                    err
                );
                std::process::exit(1);
            }
        };

        config
    });

    match result {
        Ok(config) if !config.is_null() => write_stdout(&ConfigProviderResponse::new(config)),
        Ok(_) => {}
        Err(_) => {
            eprintln!("config-roulette: timed out");
            std::process::exit(1);
        }
    }
}

fn describe(request: &ConfigProviderRequest) -> serde_json::Value {
    let args: RouletteArgs = request
        .args
        .as_ref()
        .and_then(|v| serde_json::from_value(v.clone()).ok())
        .unwrap_or_else(|| RouletteArgs {
            routes: "~/.config/xfetch/routes.json".to_string(),
            strategy: default_strategy(),
        });
    let routes_path = expand_path(&args.routes);
    let content = match std::fs::read_to_string(&routes_path) {
        Ok(content) => content,
        Err(err) => {
            eprintln!(
                "Failed to read routes file '{}': {}",
                routes_path.display(),
                err
            );
            std::process::exit(1);
        }
    };
    let routes: Vec<Route> = match serde_json::from_str(&content) {
        Ok(routes) => routes,
        Err(err) => {
            eprintln!("Failed to parse routes file: {}", err);
            std::process::exit(1);
        }
    };
    let mut used = std::collections::HashSet::new();
    let resources = routes
        .iter()
        .enumerate()
        .map(|(index, route)| {
            let id = resource_id(route, index, &mut used);
            let name = if route._name.trim().is_empty() {
                id.clone()
            } else {
                route._name.clone()
            };
            let mut resource = ProviderResource::new(id, name, route.path.clone());
            resource.metadata = Some(serde_json::json!({
                "strategy": format!("{:?}", args.strategy).to_lowercase(),
            }));
            resource
        })
        .collect();
    let response = ConfigProviderResponse::with_resources(resources);
    write_stdout(&response);
    serde_json::Value::Null
}

fn find_resource<'a>(routes: &'a [Route], resource: &str) -> Option<&'a Route> {
    if let Ok(index) = resource.parse::<usize>()
        && let Some(route) = routes.get(index)
    {
        return Some(route);
    }
    routes
        .iter()
        .enumerate()
        .find(|(index, route)| {
            let id = if route._name.trim().is_empty() {
                format!("route-{index}")
            } else {
                route._name.clone()
            };
            id == resource || route._name == resource || route.path == resource
        })
        .map(|(_, route)| route)
}

fn resource_id(
    route: &Route,
    index: usize,
    used: &mut std::collections::HashSet<String>,
) -> String {
    let base = if route._name.trim().is_empty() {
        format!("route-{index}")
    } else {
        route._name.trim().to_string()
    };
    if used.insert(base.clone()) {
        base
    } else {
        let id = format!("{base}-{index}");
        used.insert(id.clone());
        id
    }
}

fn chrono_day() -> u32 {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    (secs / 86400) as u32
}

fn expand_path(path: &str) -> std::path::PathBuf {
    if let Some(rest) = path.strip_prefix('~') {
        // Windows has no HOME; USERPROFILE is the equivalent.
        let home = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE"));
        if let Ok(home) = home {
            return std::path::PathBuf::from(home).join(rest.strip_prefix('/').unwrap_or(rest));
        }
    }
    std::path::PathBuf::from(path)
}

fn read_stdin<T: serde::de::DeserializeOwned>() -> Result<T, String> {
    let mut input = String::new();
    std::io::stdin()
        .read_to_string(&mut input)
        .map_err(|e| format!("Failed to read stdin: {}", e))?;
    serde_json::from_str(&input).map_err(|e| format!("Failed to parse request: {}", e))
}

fn write_stdout<T: serde::Serialize>(value: &T) {
    let body = serde_json::to_vec(value).expect("Failed to serialize response");
    let mut stdout = std::io::stdout();
    stdout.write_all(&body).expect("Failed to write response");
    stdout.flush().expect("Failed to flush stdout");
}

#[cfg(test)]
mod tests;
