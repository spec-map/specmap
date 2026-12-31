class User < ApplicationRecord
  has_many :enrollments, dependent: :destroy
  has_many :libraries, through: :enrollments

  validates :email, presence: true, uniqueness: true
end
