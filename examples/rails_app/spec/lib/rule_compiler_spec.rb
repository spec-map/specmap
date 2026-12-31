RSpec.describe RuleCompiler do
  it "applies the discount rule" do
    expect(described_class.discount(150)).to eq(140)
  end
end
