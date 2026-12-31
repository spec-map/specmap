module Api
  class ShelfItemForm < ApplicationForm
    attribute :data

    validates :data, presence: true
    validate :data_is_hash

    private

    def data_is_hash
      errors.add(:data, "must be an object") unless data.is_a?(Hash)
    end
  end
end
