module Authentication
  extend ActiveSupport::Concern

  included do
    before_action :remember_source_context
    before_action :authenticate!
  end

  def current_user = @current_user ||= User.find_by(id: request.headers["X-User-Id"])
  alias_method :pundit_user, :current_user

  private

  def remember_source_context = request.env["example.source_context"] = SourceContext.capture

  def authenticate! = (render json: { error: "unauthorized" }, status: :unauthorized unless current_user)
end
