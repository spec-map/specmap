RSpec.describe Partners::Distributor do
  it "uses the distributor host" do
    expect(create(:distributor_partner).sync_url).to include("api.distributor.example.test")
  end
end
