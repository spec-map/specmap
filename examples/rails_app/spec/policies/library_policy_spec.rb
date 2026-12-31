RSpec.describe LibraryPolicy do
  it "only lets owners manage" do
    library = create(:library)
    owner = create(:enrollment, library: library, role: :owner).user
    editor = create(:enrollment, library: library, role: :editor).user

    expect(described_class.new(owner, library).manage?).to be(true)
    expect(described_class.new(editor, library).manage?).to be(false)
  end
end
