from django.contrib.auth.models import AbstractUser
from django.db import models

class User(AbstractUser):
    GENDER_CHOICES = [
        ('M', 'Masculin'),
        ('F', 'Féminin'),
        ('O', 'Autre'),
    ]
    
    OBJECTIVE_CHOICES = [
        ('WEIGHT_LOSS', 'Perte de poids'),
        ('BEAUTY', 'Beauté'),
        ('DETOX', 'Détox'),
        ('ENERGY', 'Énergie'),
        ('WELLNESS', 'Bien-être général'),
    ]
    
    age = models.PositiveIntegerField(null=True, blank=True)
    gender = models.CharField(max_length=1, choices=GENDER_CHOICES, blank=True)
    objectives = models.JSONField(default=list, blank=True)  # Liste d'objectifs
    phone = models.CharField(max_length=20, blank=True)
    address = models.TextField(blank=True)
    city = models.CharField(max_length=100, blank=True)
    postal_code = models.CharField(max_length=10, blank=True)
    country = models.CharField(max_length=100, blank=True)
    newsletter_subscription = models.BooleanField(default=True)
    created_at = models.DateTimeField(auto_now_add=True)
    updated_at = models.DateTimeField(auto_now=True)
    
    def __str__(self):
        return self.email

class UserProfile(models.Model):
    user = models.OneToOneField(User, on_delete=models.CASCADE, related_name='profile')
    height = models.FloatField(null=True, blank=True)  # en cm
    weight = models.FloatField(null=True, blank=True)  # en kg
    allergies = models.JSONField(default=list, blank=True)
    medical_conditions = models.TextField(blank=True)
    preferences = models.JSONField(default=dict, blank=True)  # Préférences alimentaires, etc.
    
    def __str__(self):
        return f"Profil de {self.user.email}"
