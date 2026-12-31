RSpec.describe Shelves::AddItem do
  it "adds a row" do
    shelf = create(:shelf)
    expect { described_class.new(shelf: shelf, data: { "a" => 1 }).call }.to change(shelf.rows, :count).by(1)
  end
end
