RSpec.describe "ShippingZones, read by a first spec" do
  it "ships to the United States" do
    expect(ShippingZones::DOMESTIC).to include("US")
  end
end
