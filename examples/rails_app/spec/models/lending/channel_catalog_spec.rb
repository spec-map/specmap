RSpec.describe Lending::ChannelCatalog do
  it "names the bulk platforms" do
    expect(described_class::CODING_PLATFORM_NAMES).to eq(["bulk supplier"])
  end
end
