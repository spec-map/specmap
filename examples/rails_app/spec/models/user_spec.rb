RSpec.describe User do
  it "requires a unique email" do
    create(:user, email: "a@example.test")
    expect(build(:user, email: "a@example.test")).not_to be_valid
  end
end
