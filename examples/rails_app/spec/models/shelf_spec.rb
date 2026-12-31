RSpec.describe Shelf do
  it "is publishable (Publishable concern)" do
    shelf = create(:shelf)
    expect(shelf).not_to be_published
    shelf.publish!
    expect(shelf).to be_published
  end

  it "limits rows using the i18n error message" do
    shelf = create(:shelf)
    Shelf::MAX_ROWS.times { create(:shelf_item, shelf: shelf) }
    row = build(:shelf_item, shelf: shelf)
    expect(row).not_to be_valid
    expect(row.errors.full_messages).to include("shelf has reached its row limit")
  end
end
