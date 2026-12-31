# Metaprogramming driven by config/permissions.yml and
# config/built_in_role_grants.yml: defines can_view_shelf?, can_edit_shelf?, ...
module Permissioned
  extend ActiveSupport::Concern

  ACTIONS = YAML.safe_load_file(Rails.root.join("config/permissions.yml")).fetch("actions").freeze
  GRANTS = YAML.safe_load_file(Rails.root.join("config/built_in_role_grants.yml")).freeze

  ACTIONS.each do |action|
    define_method(:"can_#{action}?") { GRANTS.fetch(role.to_s, []).include?(action) }
  end
end
