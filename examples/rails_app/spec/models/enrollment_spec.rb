RSpec.describe Enrollment do
  it "defines can_* methods from the YAML grants" do
    expect(build(:enrollment, role: :viewer)).to be_can_view_shelf
    expect(build(:enrollment, role: :viewer)).not_to be_can_edit_shelf
    expect(build(:enrollment, role: :owner)).to be_can_manage_patrons
  end
end
