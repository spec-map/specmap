RSpec.describe Shelves::Export do
  it "exports rows as CSV" do
    shelf = create(:shelf)
    create(:shelf_item, shelf: shelf, data: { "keyword" => "seo", "volume" => 10 })

    expect(described_class.new(shelf).call).to eq("keyword,volume\nseo,10\n")
  end
end
