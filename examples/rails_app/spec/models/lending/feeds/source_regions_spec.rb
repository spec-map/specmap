RSpec.describe Lending::Feeds::SourceRegions do
  it "upcases the supplier's countries" do
    expect(described_class.for("atlas")).to eq(%w[US DE BR])
  end
end
