RSpec.describe Enrollment do
  it "lets an owner manage members" do
    expect(build(:owner_enrollment)).to be_can_manage_patrons
  end
end
