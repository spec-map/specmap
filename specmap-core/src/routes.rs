use crate::glob::matches_any;
use regex::Regex;
use std::sync::LazyLock;

static REQUEST_HANDLING: LazyLock<Vec<String>> = LazyLock::new(|| {
    [
        "spec/{requests,routing,controllers,system,features,integration}/**",
        "app/controllers/**",
        "app/views/**",
    ]
    .iter()
    .map(|glob| glob.to_string())
    .collect()
});

static URL_BUILDING: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"\w_(?:path|url)\b|\b(?:url_for|url_helpers|polymorphic_\w+|redirect_to|link_to|button_to|form_with|form_for|route_to|be_routable)\b",
    )
    .unwrap()
});

pub fn handles_requests(file: &str) -> bool {
    matches_any(file, &REQUEST_HANDLING)
}

pub fn builds_urls(source: &str) -> bool {
    URL_BUILDING.is_match(source)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_url_building_in_a_path_helper() {
        assert!(builds_urls("export_api_shelf_path(shelf)"));
    }

    #[test]
    fn finds_url_building_in_redirect_to() {
        assert!(builds_urls("redirect_to root_url"));
    }

    #[test]
    fn finds_url_building_in_url_helpers() {
        assert!(builds_urls("include Rails.application.routes.url_helpers"));
    }

    #[test]
    fn finds_url_building_in_url_for() {
        assert!(builds_urls("url_for(action: :show)"));
    }

    #[test]
    fn finds_url_building_in_polymorphic_path() {
        assert!(builds_urls("polymorphic_path([:api, shelf])"));
    }

    #[test]
    fn finds_url_building_in_link_to() {
        assert!(builds_urls("link_to \"Shelf\", shelf"));
    }

    #[test]
    fn finds_url_building_in_button_to() {
        assert!(builds_urls("button_to \"Delete\", shelf, method: :delete"));
    }

    #[test]
    fn finds_url_building_in_form_with() {
        assert!(builds_urls("form_with model: shelf do |f|"));
    }

    #[test]
    fn finds_url_building_in_form_for() {
        assert!(builds_urls("form_for shelf do |f|"));
    }

    #[test]
    fn finds_url_building_in_a_route_to_matcher() {
        assert!(builds_urls(
            "expect(get: \"/api/shelves\").to route_to(\"api/shelves#index\")"
        ));
    }

    #[test]
    fn finds_url_building_in_be_routable() {
        assert!(builds_urls("expect(get: \"/x\").not_to be_routable"));
    }

    #[test]
    fn finds_url_building_in_any_url_suffixed_helper() {
        assert!(builds_urls("cdn_image_url(model)"));
    }

    #[test]
    fn finds_none_in_a_plain_lookup() {
        assert!(!builds_urls("Shelf.find(id).name"));
    }

    #[test]
    fn finds_none_in_a_constant() {
        assert!(!builds_urls("ROUTE = 1"));
    }

    #[test]
    fn finds_none_in_an_endless_method() {
        assert!(!builds_urls("def export = rows.to_csv"));
    }

    #[test]
    fn treats_request_specs_as_request_handling() {
        assert!(handles_requests("spec/requests/api/shelves_spec.rb"));
    }

    #[test]
    fn treats_routing_specs_as_request_handling() {
        assert!(handles_requests("spec/routing/api_routing_spec.rb"));
    }

    #[test]
    fn treats_controller_specs_as_request_handling() {
        assert!(handles_requests(
            "spec/controllers/shelves_controller_spec.rb"
        ));
    }

    #[test]
    fn treats_system_specs_as_request_handling() {
        assert!(handles_requests("spec/system/sign_in_spec.rb"));
    }

    #[test]
    fn treats_feature_specs_as_request_handling() {
        assert!(handles_requests("spec/features/sign_in_spec.rb"));
    }

    #[test]
    fn treats_integration_specs_as_request_handling() {
        assert!(handles_requests("spec/integration/flow_spec.rb"));
    }

    #[test]
    fn treats_controllers_as_request_handling() {
        assert!(handles_requests(
            "app/controllers/api/shelves_controller.rb"
        ));
    }

    #[test]
    fn treats_views_as_request_handling() {
        assert!(handles_requests("app/views/shelves/show.html.erb"));
    }

    #[test]
    fn does_not_treat_model_specs_as_request_handling() {
        assert!(!handles_requests("spec/models/shelf_spec.rb"));
    }

    #[test]
    fn does_not_treat_models_as_request_handling() {
        assert!(!handles_requests("app/models/shelf.rb"));
    }

    #[test]
    fn does_not_treat_services_as_request_handling() {
        assert!(!handles_requests("app/services/shelves/export.rb"));
    }
}
