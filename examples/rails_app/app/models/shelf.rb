class Shelf < ApplicationRecord
  include Publishable

  MAX_ROWS = 5

  belongs_to :library
  has_many :rows, class_name: "ShelfItem", dependent: :destroy

  validates :name, presence: true
end
