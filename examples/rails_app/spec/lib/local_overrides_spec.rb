RSpec.describe LocalOverrides do
  it "returns the settings as a hash" do
    expect(described_class.settings).to be_a(Hash)
  end
end
