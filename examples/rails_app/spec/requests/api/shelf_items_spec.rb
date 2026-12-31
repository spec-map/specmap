RSpec.describe "Api::ShelfItems" do
  let(:user) { create(:user) }
  let(:shelf) { create(:shelf) }

  before { create(:enrollment, user: user, library: shelf.library, role: :editor) }

  it "adds a row" do
    post "/api/shelves/#{shelf.id}/rows", params: { data: { a: 1 } }, headers: auth_headers(user)
    expect(response).to have_http_status(:created)
  end

  it "rejects an empty payload" do
    post "/api/shelves/#{shelf.id}/rows", params: {}, headers: auth_headers(user)
    expect(response).to have_http_status(:unprocessable_entity)
  end

  it "returns the row limit error" do
    Shelf::MAX_ROWS.times { create(:shelf_item, shelf: shelf) }
    post "/api/shelves/#{shelf.id}/rows", params: { data: { a: 1 } }, headers: auth_headers(user)
    expect(response.parsed_body.dig("errors", "base")).to include("shelf has reached its row limit")
  end

  it "forbids viewers" do
    Enrollment.where(user: user).update_all(role: "viewer")
    post "/api/shelves/#{shelf.id}/rows", params: { data: { a: 1 } }, headers: auth_headers(user)
    expect(response).to have_http_status(:forbidden)
  end
end
