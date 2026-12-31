RSpec.describe SnapshotStore do
  after { FileUtils.rm_rf(Rails.root.join("storage")) }

  it "reads back what it saved" do
    described_class.save("weekly", "42 rows")
    expect(described_class.load("weekly")).to eq("42 rows")
  end
end
