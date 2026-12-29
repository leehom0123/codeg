//! Runtime model selection shared by model discovery and explicit launch checks.
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::acp::types::{
    SessionConfigKindInfo, SessionConfigOptionInfo, SessionConfigSelectOptionInfo,
};

#[derive(Debug, Clone, Default, Deserialize)]
pub struct ModelSelection {
    pub model: Option<String>,
    pub reasoning: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ModelInfo {
    pub name: String,
    pub slug: String,
    /// None means the runtime did not advertise levels for this model.
    pub reasoning: Option<Vec<String>>,
    pub reasoning_option_id: Option<String>,
    /// Never infer a context window from a model's name.
    pub context_window: Option<u64>,
}

pub(crate) fn is_model(option: &SessionConfigOptionInfo) -> bool {
    match option.category.as_deref() {
        Some("model") => true,
        Some("mode") => false,
        _ => option.id == "model",
    }
}

pub(super) fn is_reasoning(option: &SessionConfigOptionInfo) -> bool {
    if option.category.as_deref() == Some("mode") {
        return false;
    }
    matches!(
        option.category.as_deref(),
        Some("thought_level" | "reasoning_effort" | "effort")
    ) || matches!(
        option.id.as_str(),
        "thought_level" | "reasoning_effort" | "effort"
    )
}

fn choices(option: &SessionConfigOptionInfo) -> Vec<&SessionConfigSelectOptionInfo> {
    match &option.kind {
        SessionConfigKindInfo::Select(select) => select
            .options
            .iter()
            .chain(select.groups.iter().flat_map(|group| group.options.iter()))
            .collect(),
        SessionConfigKindInfo::Boolean(_) => Vec::new(),
    }
}

pub(crate) fn current_model(options: &[SessionConfigOptionInfo]) -> Option<&str> {
    match &options.iter().find(|option| is_model(option))?.kind {
        SessionConfigKindInfo::Select(select) => Some(&select.current_value),
        SessionConfigKindInfo::Boolean(_) => None,
    }
}

pub fn model_catalog(
    options: &[SessionConfigOptionInfo],
    selected_model: Option<&str>,
) -> Vec<ModelInfo> {
    let Some(model) = options.iter().find(|option| is_model(option)) else {
        return Vec::new();
    };
    let current_model = selected_model.or_else(|| current_model(options));
    let current_reasoning = options.iter().find(|option| is_reasoning(option));
    choices(model)
        .into_iter()
        .map(|choice| ModelInfo {
            name: choice.name.clone(),
            slug: choice.value.clone(),
            reasoning: choice
                .reasoning_efforts
                .as_ref()
                .map(|effort| effort.values.clone())
                .or_else(|| {
                    (Some(choice.value.as_str()) == current_model)
                        .then(|| {
                            current_reasoning.map(|option| {
                                choices(option)
                                    .iter()
                                    .map(|choice| choice.value.clone())
                                    .collect()
                            })
                        })
                        .flatten()
                }),
            reasoning_option_id: current_reasoning.map(|option| option.id.clone()),
            context_window: choice.context_window,
        })
        .collect()
}

impl ModelSelection {
    pub fn is_empty(&self) -> bool {
        self.model.is_none() && self.reasoning.is_none()
    }

    /// Resolve public model/reasoning arguments to the agent's actual option ids.
    /// Probe with the model first: reasoning choices can change with the model.
    pub fn resolve(
        &self,
        options: &[SessionConfigOptionInfo],
    ) -> Result<BTreeMap<String, String>, String> {
        let mut result = BTreeMap::new();
        for (name, value, predicate) in [
            (
                "model",
                &self.model,
                is_model as fn(&SessionConfigOptionInfo) -> bool,
            ),
            (
                "reasoning",
                &self.reasoning,
                is_reasoning as fn(&SessionConfigOptionInfo) -> bool,
            ),
        ] {
            let Some(value) = value else {
                continue;
            };
            let option = options
                .iter()
                .find(|option| predicate(option))
                .ok_or_else(|| {
                    format!("{name} is not supported by this agent; available options: []")
                })?;
            if !choices(option).iter().any(|choice| &choice.value == value) {
                return Err(format!(
                    "invalid {name} {value:?}; available options: {}",
                    available(option)
                ));
            }
            result.insert(option.id.clone(), value.clone());
        }
        Ok(result)
    }
}

#[derive(Debug, Serialize)]
pub struct PermissionMode {
    pub mode_id: String,
    pub name: String,
}

#[derive(Debug, Serialize)]
pub struct AgentOptions {
    pub model_option_id: Option<String>,
    pub models: Vec<ModelInfo>,
    pub modes: Vec<PermissionMode>,
}

/// Only expose the live model and reasoning selectors. Permission mode is
/// inherited separately and other settings are not create_session inputs.
pub(crate) fn current_session_config(
    options: &[SessionConfigOptionInfo],
) -> BTreeMap<String, String> {
    let mut values = BTreeMap::new();
    for selector in [is_model as fn(&SessionConfigOptionInfo) -> bool, is_reasoning] {
        let Some(option) = options.iter().find(|o| selector(o)) else {
            continue;
        };
        if let SessionConfigKindInfo::Select(select) = &option.kind {
            if !select.current_value.trim().is_empty() {
                values.insert(option.id.clone(), select.current_value.clone());
            }
        }
    }
    values
}

impl AgentOptions {
    pub(super) fn session_guidance(
        &self,
        target: crate::models::AgentType,
        caller: Option<(crate::models::AgentType, Option<String>)>,
    ) -> serde_json::Value {
        let same_agent = caller.as_ref().map(|(agent, _)| *agent == target);
        let inherited = caller.filter(|(agent, _)| *agent == target).and_then(|(_, mode)| mode);
        let required = if self.modes.is_empty() {
            Some(false)
        } else {
            same_agent.map(|same| !same)
        };
        let models: Vec<_> = self.models.iter().map(|model| {
            let mut row = serde_json::json!(model);
            let keys: Vec<_> = self.model_option_id.iter()
                .chain(model.reasoning_option_id.iter())
                .collect();
            row["config_keys"] = serde_json::json!(keys);
            row
        }).collect();
        serde_json::json!({
            "agent_type": target.as_wire(),
            "model_option_id": self.model_option_id,
            "models": models,
            "modes": self.modes,
            "inherited_mode_id": inherited,
            "mode_id_required": required,
        })
    }
}

pub(crate) fn permission_modes(
    snapshot: &crate::acp::types::AgentOptionsSnapshot,
) -> Vec<PermissionMode> {
    if let Some(option) = snapshot.config_options.iter().find(|option| {
        option.category.as_deref() == Some("mode")
            && matches!(option.kind, SessionConfigKindInfo::Select(_))
    }) {
        return choices(option)
            .into_iter()
            .map(|choice| PermissionMode {
                mode_id: choice.value.clone(),
                name: choice.name.clone(),
            })
            .collect();
    }
    snapshot
        .modes
        .iter()
        .flat_map(|legacy| &legacy.available_modes)
        .map(|mode| PermissionMode {
            mode_id: mode.id.clone(),
            name: mode.name.clone(),
        })
        .collect()
}

pub(crate) fn validate_create_option_ids(
    options: &[SessionConfigOptionInfo],
    values: &BTreeMap<String, String>,
) -> Result<(), String> {
    let model = options.iter().find(|option| is_model(option));
    let reasoning = options.iter().find(|option| is_reasoning(option));
    let expected: Vec<_> = [model, reasoning].into_iter().flatten().collect();
    if expected.len() != values.len()
        || expected.iter().any(|option| !values.contains_key(&option.id))
    {
        let ids = expected.iter().map(|option| option.id.as_str()).collect::<Vec<_>>();
        return Err(format!(
            "Use these config_values keys: {ids:?}. Get the model slug and reasoning level from list_agent_options."
        ));
    }
    for option in expected {
        let value = &values[&option.id];
        if !choices(option).iter().any(|choice| &choice.value == value) {
            return Err(format!(
                "Invalid {}={value:?}. Available options: {}",
                option.id, available(option)
            ));
        }
    }
    Ok(())
}

fn available(option: &SessionConfigOptionInfo) -> String {
    match &option.kind {
        SessionConfigKindInfo::Boolean(_) => "true, false".into(),
        SessionConfigKindInfo::Select(_) => choices(option)
            .iter()
            .map(|choice| format!("{} ({})", choice.name, choice.value))
            .collect::<Vec<_>>()
            .join(", "),
    }
}

/// Shared post-start check for explicit selections. The caller must wait for
/// session readiness before validating; a rejected override must never reach a prompt.
pub fn validate_config_values(
    options: &[SessionConfigOptionInfo],
    requested: &BTreeMap<String, String>,
) -> Result<(), String> {
    let actual = crate::acp::connection::current_config_option_values(options);
    for (key, value) in requested {
        if actual.get(key) != Some(value) {
            let option = options.iter().find(|option| &option.id == key);
            return Err(format!(
                "could not apply config {key}={value:?}; actual: {:?}; available options: {}",
                actual.get(key),
                option.map(available).unwrap_or_else(|| "[]".into())
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn options() -> Vec<SessionConfigOptionInfo> {
        serde_json::from_value(json!([
            {"id":"provider/model", "name":"Model", "category":"model", "description":null,
             "kind":{"type":"select", "current_value":"a", "options":[
                 {"value":"a","name":"Alpha","description":null,"context_window":131072,"reasoning_efforts":{"values":["low","high"],"recommended":"high"}},
                 {"value":"b","name":"Beta","description":null}],"groups":[]}},
            {"id":"thinking", "name":"Thinking", "category":"thought_level", "description":null,
             "kind":{"type":"select", "current_value":"low", "options":[
                 {"value":"low","name":"Low","description":null},
                 {"value":"high","name":"High","description":null}],"groups":[]}}
        ])).unwrap()
    }

    #[test]
    fn session_guidance_separates_current_and_target_keys_and_permissions() {
        use crate::models::AgentType::{ClaudeCode, Codex};
        let current = Some((ClaudeCode, Some("safe".to_string())));
        for (target, key, required) in [
            (ClaudeCode, "effort", false),
            (Codex, "reasoning_effort", true),
        ] {
            let mut selectors = options();
            selectors[0].id = "model".into();
            selectors[1].id = key.into();
            let mut mode = selectors[0].clone();
            mode.category = Some("mode".into());
            mode.id = "mode".into();
            selectors.push(mode);
            let mut unrelated = selectors[0].clone();
            unrelated.category = None;
            unrelated.id = "other_setting".into();
            selectors.push(unrelated);

            let active = current_session_config(&selectors);
            assert_eq!(active.len(), 2);
            assert_eq!(active["model"], "a");
            assert_eq!(active[key], "low");
            validate_create_option_ids(&selectors, &active).unwrap();
            let mut wrong = active.clone();
            let value = wrong.remove(key).unwrap();
            let other = if required { "effort" } else { "reasoning_effort" };
            wrong.insert(other.into(), value);
            let error = validate_create_option_ids(&selectors, &wrong).unwrap_err();
            assert!(error.contains(&format!("{key:?}")));
            assert!(!error.contains(&format!("{other:?}")));
            let mut catalog = AgentOptions {
                model_option_id: Some("model".into()),
                models: model_catalog(&selectors, None),
                modes: vec![PermissionMode {
                    mode_id: "safe".into(),
                    name: "Safe".into(),
                }],
            };
            catalog.models[1].reasoning_option_id = None;
            let answer = catalog.session_guidance(target, current.clone());
            assert_eq!(answer["mode_id_required"], required);
            assert_eq!(answer["inherited_mode_id"].as_str(), (!required).then_some("safe"));
            assert_eq!(answer["models"][0]["config_keys"], json!(["model", key]));
            assert_eq!(answer["models"][1]["config_keys"], json!(["model"]));
            assert!(catalog.session_guidance(target, None)["mode_id_required"].is_null());
            catalog.modes.clear();
            assert_eq!(catalog.session_guidance(target, current.clone())["mode_id_required"], false);
        }
    }

    #[test]
    fn lists_actual_model_names_efforts_and_unknown_context() {
        let catalog = model_catalog(&options(), None);
        assert_eq!(catalog[0].slug, "a");
        assert_eq!(catalog[0].name, "Alpha");
        assert_eq!(
            catalog[0].reasoning,
            Some(vec!["low".into(), "high".into()])
        );
        assert_eq!(catalog[0].context_window, Some(131072));
        // A model without per-model metadata cannot borrow another model's levels.
        assert_eq!(catalog[1].reasoning, None);
    }

    #[test]
    fn selection_uses_runtime_option_ids_and_rejects_unknown_values() {
        let selected = ModelSelection {
            model: Some("a".into()),
            reasoning: Some("high".into()),
        };
        let values = selected.resolve(&options()).unwrap();
        assert_eq!(values.get("provider/model").map(String::as_str), Some("a"));
        assert_eq!(values.get("thinking").map(String::as_str), Some("high"));
        let options = options();
        let catalog = model_catalog(&options, None);
        let listed = &catalog[0];
        let request = BTreeMap::from([
            ("provider/model".into(), listed.slug.clone()),
            (
                listed.reasoning_option_id.clone().unwrap(),
                listed.reasoning.as_ref().unwrap()[1].clone(),
            ),
        ]);
        assert_eq!(request, values);
        assert!(validate_create_option_ids(&options, &request).is_ok());
        assert!(validate_create_option_ids(
            &options,
            &BTreeMap::from([
                ("provider/model".into(), listed.slug.clone()),
                ("mode".into(), "agent-full-access".into()),
            ])
        )
        .is_err());
        let bad = ModelSelection {
            model: Some("missing".into()),
            reasoning: None,
        };
        let error = bad.resolve(&options).unwrap_err();
        assert!(error.contains("Alpha"));
        assert!(error.contains("a"));
        assert!(error.contains("b"));
    }

    #[test]
    fn create_accepts_only_the_options_the_agent_exposes() {
        let mut options = options();
        let model = BTreeMap::from([("provider/model".into(), "a".into())]);
        assert!(validate_create_option_ids(&options, &model).is_err());
        options.pop();
        assert!(validate_create_option_ids(&options, &model).is_ok());
        assert!(validate_create_option_ids(&options, &BTreeMap::new()).is_err());
        assert!(validate_create_option_ids(&[], &BTreeMap::new()).is_ok());
        assert!(validate_create_option_ids(&[], &model).is_err());
        let invalid = BTreeMap::from([("provider/model".into(), "missing".into())]);
        assert!(validate_create_option_ids(&options, &invalid).is_err());
    }

    #[test]
    fn model_dependent_levels_belong_to_applied_model_not_probe_default() {
        let mut options = options();
        if let SessionConfigKindInfo::Select(select) = &mut options[0].kind {
            select.options[0].reasoning_efforts = None;
        }
        let catalog = model_catalog(&options, Some("b"));
        assert_eq!(catalog[0].reasoning, None);
        assert_eq!(
            catalog[1].reasoning,
            Some(vec!["low".into(), "high".into()])
        );
    }

    #[test]
    fn explicit_configuration_must_match_actual_values() {
        let requested = BTreeMap::from([("thinking".into(), "high".into())]);
        let error = validate_config_values(&options(), &requested).unwrap_err();
        assert!(error.contains("thinking"));
        assert!(error.contains("low"));
        assert!(error.contains("high"));
    }
}
