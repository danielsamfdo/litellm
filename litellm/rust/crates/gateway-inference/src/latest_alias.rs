//! A deployment named by a cost map alias, such as `anthropic/claude-haiku-latest`. The provider is
//! sent the model the alias stands for, and the call is shaped and priced as that model
//! (`resolve_model_latest_alias` in `litellm/litellm_core_utils/model_latest_aliases.py`). The alias
//! is read from the cost map of each call, so a refresh that moves it moves the next call.

use std::borrow::Cow;

use litellm_model_catalog::Catalog;
use litellm_router_core::registry::Deployment;

/// `deployment` with the model `catalog` says its alias stands for, under the provider prefix it
/// was written with, or `deployment` itself where its model is no alias of its provider.
pub(crate) fn resolved<'a>(deployment: &'a Deployment, catalog: &Catalog) -> Cow<'a, Deployment> {
    match model(deployment, catalog) {
        Some(model) => {
            let mut resolved = deployment.clone();
            resolved.params.model = model;
            Cow::Owned(resolved)
        }
        None => Cow::Borrowed(deployment),
    }
}

fn model(deployment: &Deployment, catalog: &Catalog) -> Option<String> {
    let provider = deployment.provider();
    let written = deployment.params.model.as_str();
    let provider_prefix = format!("{provider}/");
    let name = written.strip_prefix(&provider_prefix);
    let target = target(catalog, provider, name.unwrap_or(written))?;
    let target = target.strip_prefix(&provider_prefix).unwrap_or(target);
    Some(match name {
        Some(_) => format!("{provider_prefix}{target}"),
        None => target.to_owned(),
    })
}

/// A name with no prefix is an alias of `provider` only where the row it stands for is that
/// provider's, so `claude-haiku-latest` of Bedrock is never read as Anthropic's.
fn target<'a>(catalog: &'a Catalog, provider: &str, name: &str) -> Option<&'a str> {
    let aliases = catalog.aliases();
    let of_provider = |target: &&String| {
        catalog
            .get(target)
            .and_then(|row| row.get("litellm_provider")?.as_str())
            == Some(provider)
    };
    aliases
        .get(&format!("{provider}/{name}"))
        .or_else(|| aliases.get(name).filter(of_provider))
        .map(String::as_str)
}

#[cfg(test)]
mod tests {
    use litellm_model_catalog::CostMap;
    use rstest::rstest;
    use serde_json::json;

    use super::*;

    #[rstest]
    #[case::of_anthropic(json!({"model": "anthropic/claude-haiku-latest"}), "anthropic/claude-haiku-5-5")]
    #[case::with_no_prefix(
        json!({"model": "claude-haiku-latest", "custom_llm_provider": "anthropic"}),
        "claude-haiku-5-5"
    )]
    #[case::whose_target_has_a_prefix(
        json!({"model": "azure_ai/claude-haiku-latest"}),
        "azure_ai/claude-haiku-5-5"
    )]
    #[case::whose_target_is_a_bedrock_id(
        json!({"model": "bedrock/claude-haiku-latest"}),
        "bedrock/global.anthropic.claude-haiku-5-5"
    )]
    #[case::of_another_provider(
        json!({"model": "claude-haiku-latest", "custom_llm_provider": "openrouter"}),
        "claude-haiku-latest"
    )]
    #[case::no_alias(json!({"model": "anthropic/claude-haiku-5-5"}), "anthropic/claude-haiku-5-5")]
    fn a_deployment_is_called_as_the_model_its_alias_stands_for(
        #[case] params: serde_json::Value,
        #[case] called: &str,
    ) {
        let spec = json!({"model_name": "claude", "litellm_params": params});
        let deployment = Deployment::from_spec(serde_json::from_value(spec).unwrap()).unwrap();
        let cost_map = CostMap::from_bundled();

        assert_eq!(
            resolved(&deployment, cost_map.catalog()).params.model,
            called
        );
    }
}
