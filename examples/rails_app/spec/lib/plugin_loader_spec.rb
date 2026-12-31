RSpec.describe PluginLoader do
  it "quotes shipping through the compiled plugin" do
    expect(described_class.shipping_quote(2)).to eq(6)
  end
end
