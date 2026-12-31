RSpec.describe "work done in a Ractor" do
  it "sums in another ractor" do
    ractor = Ractor.new { RactorTally.new.sum([1, 2, 3]) }
    expect(ractor.value).to eq(6)
  end
end
