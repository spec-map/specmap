RSpec.describe Lending::HoldChannel do
  it "treats bulk_supplier as a bulk channel" do
    expect(described_class.bulk?("bulk_supplier")).to be(true)
  end

  it "does not treat online_supplier as a bulk channel" do
    expect(described_class.bulk?("online_supplier")).to be(false)
  end
end
