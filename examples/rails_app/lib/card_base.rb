class CardBase
  def self.fields(*names)
    @fields = names
  end

  def self.render(attributes)
    attributes.slice(*@fields)
  end
end
