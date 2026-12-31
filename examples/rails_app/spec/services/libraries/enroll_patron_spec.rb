RSpec.describe Libraries::EnrollPatron do
  let(:library) { create(:library, plan: "free") }

  it "adds the member and enqueues the invitation" do
    expect { described_class.new(library: library, user: create(:user)).call }
      .to have_enqueued_mail(WelcomeMailer, :welcome)
  end

  it "enforces the plan seat limit" do
    create_list(:enrollment, 2, library: library)
    expect { described_class.new(library: library, user: create(:user)).call }
      .to raise_error(ArgumentError, /no seats/)
  end
end
