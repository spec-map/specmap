RSpec.describe Lending::Feeds::RegionLists::Atlas do
  it "lists lowercase country codes" do
    expect(described_class.valid_regions).to all(match(/\A[a-z]{2}\z/))
  end
end
