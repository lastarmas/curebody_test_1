from django.contrib import admin
from django.contrib.auth.admin import UserAdmin
from .models import User, UserProfile

@admin.register(User)
class CustomUserAdmin(UserAdmin):
    list_display = ('email', 'first_name', 'last_name', 'age', 'gender', 'is_staff', 'created_at')
    list_filter = ('gender', 'is_staff', 'is_active', 'created_at')
    search_fields = ('email', 'first_name', 'last_name')
    ordering = ('-created_at',)
    
    fieldsets = UserAdmin.fieldsets + (
        ('Informations personnelles', {
            'fields': ('age', 'gender', 'objectives', 'phone', 'address', 
                      'city', 'postal_code', 'country', 'newsletter_subscription')
        }),
    )

@admin.register(UserProfile)
class UserProfileAdmin(admin.ModelAdmin):
    list_display = ('user', 'height', 'weight')
    search_fields = ('user__email', 'user__first_name', 'user__last_name')
