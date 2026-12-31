RSpec.describe Library do
  it "validates the plan against config/pricing.yml" do
    expect(build(:library, plan: "bogus")).not_to be_valid
    expect(build(:library, plan: "team")).to be_valid
  end

  it "exposes the seat limit of its plan" do
    expect(build(:library, plan: "team").seat_limit).to eq(10)
  end

  it "finds by slug through the slugify SQL function" do
    library = create(:library, name: "Acme Inc!")
    expect(described_class.by_slug("acme-inc")).to contain_exactly(library)
  end
end
