# STI base. Subclasses are "code-less": all behaviour lives here, so line
# coverage never attributes it to the subclass files.
class Partner < ApplicationRecord
  belongs_to :library

  validates :type, presence: true

  def display_name = type.demodulize.titleize
  def sync_url = "https://#{supplier_host}/sync/#{library_id}"

  def supplier_host = raise(NotImplementedError)
end
