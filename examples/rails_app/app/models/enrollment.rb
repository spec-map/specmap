class Enrollment < ApplicationRecord
  include Permissioned

  belongs_to :user
  belongs_to :library

  enum :role, { viewer: "viewer", editor: "editor", owner: "owner" }
end
