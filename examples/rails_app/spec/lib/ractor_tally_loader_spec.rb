RSpec.describe RactorTally do
  it "sums in the main ractor" do
    expect(described_class.new.sum([1])).to eq(1)
  end
end
