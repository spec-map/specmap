RSpec.describe "Admin::Libraries" do
  let(:library) { create(:library) }
  let(:owner) { create(:enrollment, library: library, role: :owner).user }

  it "lets owners change the plan" do
    patch "/admin/libraries/#{library.id}", params: { plan: "team" }, headers: auth_headers(owner)
    expect(library.reload.plan).to eq("team")
  end

  it "forbids non-owners" do
    editor = create(:enrollment, library: library, role: :editor).user
    patch "/admin/libraries/#{library.id}", params: { plan: "team" }, headers: auth_headers(editor)
    expect(response).to have_http_status(:forbidden)
  end
end
