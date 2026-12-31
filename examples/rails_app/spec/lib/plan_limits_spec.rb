RSpec.describe PlanLimits do
  it "reads the row limit from the YAML file" do
    expect(described_class.max_rows).to eq(500)
  end
end
