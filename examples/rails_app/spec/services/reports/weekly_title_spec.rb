RSpec.describe "weekly report title helper" do
  it "names the library" do
    expect(weekly_report_title("Acme")).to eq("Weekly report for Acme")
  end
end
