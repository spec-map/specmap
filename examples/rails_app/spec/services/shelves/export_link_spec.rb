RSpec.describe Shelves::ExportLink do
  it "builds the export path from the routes" do
    expect(described_class.for(7)).to eq("/api/shelves/7/export")
  end
end
