class HexColorValidator < ActiveModel::EachValidator
  PATTERN = /\A#\h{6}\z/

  def validate_each(record, attribute, value)
    return if value.blank? || value.match?(PATTERN)

    record.errors.add(attribute, :invalid)
  end
end
