RSpec.describe Api::ShelfItemForm do
  it "requires a hash payload" do
    expect(described_class.new(data: nil)).not_to be_valid
    expect(described_class.new(data: "x")).not_to be_valid
    expect(described_class.new(data: { "a" => 1 })).to be_valid
  end
end
