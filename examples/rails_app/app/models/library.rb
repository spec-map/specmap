class Library < ApplicationRecord
  has_many :enrollments, dependent: :destroy
  has_many :users, through: :enrollments
  has_many :shelves, dependent: :destroy
  has_many :exhibits, dependent: :destroy
  has_many :partners, dependent: :destroy

  validates :name, presence: true
  validates :plan, inclusion: { in: ->(_) { Pricing::PlanLookup.plan_names } }

  # Uses the slugify() SQL function from db/functions/slugify.sql
  scope :by_slug, ->(slug) { where("slugify(name) = ?", slug) }

  def seat_limit = Pricing::PlanLookup.seats(plan)
end
