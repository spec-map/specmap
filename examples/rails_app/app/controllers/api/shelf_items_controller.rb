module Api
  class ShelfItemsController < ApplicationController
    def create
      shelf = Shelf.find(params[:shelf_id])
      authorize shelf, :update?
      form = Api::ShelfItemForm.new(data: params[:data]&.to_unsafe_h)
      return render(json: { errors: form.errors }, status: :unprocessable_entity) unless form.valid?

      row = Shelves::AddItem.new(shelf: shelf, data: form.data).call
      render json: row, status: :created
    rescue ActiveRecord::RecordInvalid => e
      render json: { errors: e.record.errors }, status: :unprocessable_entity
    end
  end
end
