RSpec.describe Shelves::ItemsPreloader do
  it "counts rows per shelf in one query" do
    shelf = create(:shelf)
    create_list(:shelf_item, 2, shelf: shelf)

    expect(described_class.new([shelf]).counts).to eq(shelf.id => 2)
  end
end
