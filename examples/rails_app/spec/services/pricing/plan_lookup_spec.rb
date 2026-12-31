RSpec.describe Pricing::PlanLookup do
  it "reads plans from config/pricing.yml" do
    expect(described_class.plan_names).to contain_exactly("free", "team", "enterprise")
    expect(described_class.monthly_cents("team")).to eq(9900)
  end
end
