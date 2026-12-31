module Lending
  class Hold < ApplicationRecord
    belongs_to :library

    validates :text, presence: true
  end
end
