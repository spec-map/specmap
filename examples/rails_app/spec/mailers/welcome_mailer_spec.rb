RSpec.describe WelcomeMailer do
  it "renders the invite from the ERB view and i18n" do
    enrollment = create(:enrollment, library: create(:library, name: "Acme"), role: :editor)
    mail = described_class.welcome(enrollment)

    expect(mail.subject).to eq("You've been invited to Acme")
    expect(mail.body.encoded).to include("Role: editor")
  end
end
