RSpec.describe Lending::QuotaEstimate do
  it "estimates one answer per hold and country" do
    expect(described_class.feeds("atlas", 2)).to eq(6)
  end
end
