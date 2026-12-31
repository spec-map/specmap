class ApplicationController < ActionController::API
  include Pundit::Authorization
  include Authentication

  rescue_from Pundit::NotAuthorizedError do
    render json: { error: "forbidden" }, status: :forbidden
  end
end
