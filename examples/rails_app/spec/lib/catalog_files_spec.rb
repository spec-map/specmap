RSpec.describe CatalogFiles do
  it "reads the currency through File.new" do
    expect(described_class.currency).to eq("EUR")
  end

  it "reads the region through Kernel#open" do
    expect(described_class.region).to eq("eu-west")
  end
end
