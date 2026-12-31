RSpec.describe ShelfPolicy do
  let(:shelf) { create(:shelf) }
  let(:user) { create(:user) }

  def policy_for(role)
    create(:enrollment, user: user, library: shelf.library, role: role)
    described_class.new(user, shelf)
  end

  it "lets viewers show but not update" do
    policy = policy_for(:viewer)
    expect(policy.show?).to be(true)
    expect(policy.update?).to be(false)
  end

  it "lets editors export" do
    expect(policy_for(:editor).export?).to be(true)
  end
end
