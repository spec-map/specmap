RSpec.describe FeatureFlags do
  it "reads flags from the YAML file" do
    expect(described_class.enabled?(:new_exports)).to be(true)
    expect(described_class.enabled?(:beta_search)).to be(false)
  end
end
