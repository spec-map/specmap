RSpec.describe Libraries::Create do
  it "creates the library and an owner enrollment" do
    user = create(:user)
    library = described_class.new(owner: user, name: "Acme").call

    expect(library).to be_persisted
    expect(library.enrollments.first).to have_attributes(user: user, role: "owner")
  end
end
