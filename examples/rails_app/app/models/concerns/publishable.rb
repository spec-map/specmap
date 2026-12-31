module Publishable
  extend ActiveSupport::Concern

  included do
    scope :published, -> { where.not(published_at: nil) }
  end

  def publish!(at: Time.current) = update!(published_at: at)
  def published? = published_at.present?
end
