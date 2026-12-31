RSpec.describe Reports::WeeklyDigest do
  it "lists every entry" do
    expect(build(:weekly_digest).body).to include("shelf published", "member invited")
  end
end
