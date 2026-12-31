RSpec.describe "ShippingZones, read by a second spec" do
  it "ships to Canada" do
    expect(ShippingZones::DOMESTIC).to include("CA")
  end
end
