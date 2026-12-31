class PluginLoader
  SHIPPING_PLUGIN = Rails.root.join("config/plugins/shipping_plugin.rb").to_s

  def self.shipping_quote(weight)
    unless defined?(ShippingPlugin)
      source = File.new(SHIPPING_PLUGIN).read
      RubyVM::InstructionSequence.compile(source, SHIPPING_PLUGIN, SHIPPING_PLUGIN).eval
    end
    ShippingPlugin.quote(weight)
  end
end
