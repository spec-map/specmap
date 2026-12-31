RSpec.describe Reports::RichFormatter do
  it "renders entries as a bulleted list" do
    expect(described_class.render(%w[a b])).to eq("* a\n* b")
  end
end
