RSpec.describe Lending::Hold do
  it "uses the lending_ table prefix" do
    expect(described_class.table_name).to eq("lending_holds")
  end

  it "requires text" do
    expect(build(:lending_hold, text: nil)).not_to be_valid
  end
end
