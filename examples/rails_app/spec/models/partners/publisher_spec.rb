# Publisher has no code of its own; behaviour comes from Partner.
RSpec.describe Partners::Publisher do
  it "builds its sync url through the base class" do
    partner = create(:publisher_partner)
    expect(partner.display_name).to eq("Publisher")
    expect(partner.sync_url).to eq("https://api.publisher.example.test/sync/#{partner.library_id}")
  end
end
