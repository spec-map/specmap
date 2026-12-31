class Exhibit < ApplicationRecord
  include Publishable

  belongs_to :library

  validates :name, presence: true
  validates :primary_color, hex_color: true
end
