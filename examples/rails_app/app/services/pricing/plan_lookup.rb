module Pricing
  class PlanLookup
    PLANS = YAML.safe_load_file(Rails.root.join("config/pricing.yml")).fetch("plans").freeze

    def self.plan_names = PLANS.keys
    def self.seats(plan) = PLANS.fetch(plan).fetch("seats")
    def self.monthly_cents(plan) = PLANS.fetch(plan).fetch("monthly_cents")
  end
end
